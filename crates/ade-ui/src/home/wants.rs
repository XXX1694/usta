use ade_core::asked::revealed;
use ade_core::wish::Consequence;
use ade_core::{Asked, AskedKind, EventId, TimelineItem, TraceEvent, TracePayload, Wish};
use ade_words as say;

use super::Entry;
use crate::cockpit::CockpitState;
use crate::signal::asked_at_the_end;

const PLAN_TOOL: &str = "ExitPlanMode";
const MOST_OPTIONS: usize = 6;
const LONGEST: usize = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub(crate) card: EventId,
    pub(crate) request: String,
    pub(crate) options: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Grant {
    pub(crate) card: EventId,
    pub(crate) request: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Wants {
    pub(crate) title: String,
    pub(crate) command: Option<String>,
    pub(crate) follows: Vec<Consequence>,
    pub(crate) choice: Option<Choice>,
    pub(crate) grant: Option<Grant>,
    pub(crate) is_shown: bool,
}

fn may_be_granted_here(asked: &Asked) -> bool {
    let is_whole = asked.hidden == 0 && asked.notes.is_empty();
    asked.kind == AskedKind::Command && is_whole && !asked.in_terminal
}

impl Wants {
    fn said(title: String) -> Self {
        Self {
            title,
            ..Self::default()
        }
    }

    pub(super) fn card(&self) -> Option<EventId> {
        let choice = self.choice.as_ref().map(|choice| choice.card);
        choice.or(self.grant.as_ref().map(|grant| grant.card))
    }

    pub(crate) fn of_event(event: &TraceEvent) -> Option<Self> {
        match &event.payload {
            TracePayload::Question {
                request_id,
                question,
                options,
                several,
                ..
            } => {
                let options: Vec<String> = options
                    .iter()
                    .map(|option| revealed(option).into_owned())
                    .collect();
                let length = options.iter().map(String::len).sum::<usize>() + question.len();
                let may_be_chosen = several.is_none() && !event.is_shown_elsewhere();
                let fits = !options.is_empty() && options.len() <= MOST_OPTIONS;
                Some(Self {
                    title: revealed(question.trim()).into_owned(),
                    choice: (fits && may_be_chosen && length <= LONGEST).then(|| Choice {
                        card: event.id,
                        request: request_id.clone(),
                        options,
                    }),
                    ..Self::default()
                })
            }
            TracePayload::Permission { tool, .. } if tool == PLAN_TOOL => {
                Some(Self::said(say::signal::plan_ready().to_owned()))
            }
            TracePayload::Permission {
                request_id,
                tool,
                detail,
                asked,
                ..
            } => {
                let wish = Wish::asked(tool, detail, asked.as_ref());
                let is_plain = asked.as_ref().is_some_and(may_be_granted_here);
                let may_be_granted = is_plain && wish.may_be_allowed_beside_the_chat();
                let text = asked
                    .as_ref()
                    .map_or(detail.as_str(), |asked| asked.shown());
                let text = revealed(text.trim()).into_owned();
                let has_text = !text.is_empty();
                Some(Self {
                    title: wish.wants(),
                    command: has_text.then_some(text),
                    follows: wish.consequences(),
                    choice: None,
                    grant: (may_be_granted && has_text).then(|| Grant {
                        card: event.id,
                        request: request_id.clone(),
                    }),
                    is_shown: false,
                })
            }
            _ => None,
        }
    }

    pub(super) fn of(entry: &Entry, state: &CockpitState) -> Self {
        let open = state
            .timeline(entry.session.id)
            .and_then(|timeline| timeline.awaiting_user());
        let wish = entry.line.text.clone();
        let asks_in_words = entry.asks_at_rest && open.is_none();
        let timeline = state.timeline(entry.session.id).filter(|_| asks_in_words);
        let wish = timeline.and_then(asked_at_the_end).or(wish);
        let wish = wish.unwrap_or_else(|| say::signal::wait_for_you().to_owned());
        let asked = open.and_then(|item| match item {
            TimelineItem::Permission(event) | TimelineItem::Question(event) => {
                Self::of_event(event).map(|wants| Self {
                    is_shown: event.is_shown_elsewhere(),
                    ..wants
                })
            }
            _ => None,
        });
        asked.unwrap_or(Self::said(wish))
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{Asked, AskedKind, SessionId, Stage, TraceKind};

    use super::*;

    fn asked(payload: TracePayload) -> Wants {
        let event = TraceEvent::new(
            SessionId::new(),
            Stage::Direct,
            "claude",
            TraceKind::Permission,
            "asks",
        );
        Wants::of_event(&event.with_payload(payload)).unwrap()
    }

    fn question(options: Vec<String>) -> Wants {
        one_or_many(options, false)
    }

    fn one_or_many(options: Vec<String>, many: bool) -> Wants {
        asked(TracePayload::Question {
            request_id: "r1".to_owned(),
            question: "Which port?".to_owned(),
            options,
            several: many.then(ade_core::Picks::default),
            answer: None,
            about: Vec::new(),
            settled: None,
        })
    }

    #[test]
    fn a_question_with_several_answers_is_answered_in_its_session() {
        let ports = vec!["3000".to_owned(), "8080".to_owned()];
        assert!(one_or_many(ports.clone(), false).choice.is_some());
        let many = one_or_many(ports, true);
        assert_eq!(many.title, "Which port?");
        assert_eq!(many.choice, None, "one click on Home would send one answer");
    }

    #[test]
    fn only_a_question_that_can_be_read_whole_is_answered_on_home() {
        let short = question(vec!["3000".to_owned(), "8080".to_owned()]);
        assert_eq!(short.title, "Which port?");
        assert_eq!(short.choice.unwrap().options, ["3000", "8080"]);
        assert_eq!(question(vec!["long ".repeat(200)]).choice, None);
        assert_eq!(question(Vec::new()).choice, None, "it is in the terminal");
        assert_eq!(question(vec!["one".to_owned(); 9]).choice, None);
    }

    #[test]
    fn a_request_says_all_that_its_command_does() {
        let text = "npm install left-pad\nfrobnicate --all";
        let mut card = Asked::new(AskedKind::Command, text);
        card.wish = Some(Box::new(ade_core::wish::of(text)));
        let wants = asked(TracePayload::Permission {
            request_id: "r1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "npm install left-pad".to_owned(),
            asked: Some(card),
            decision: None,
            settled: None,
        });
        assert_eq!(
            wants.title,
            "Wants to install a package and run other commands"
        );
    }

    #[test]
    fn a_request_nobody_can_read_whole_is_not_granted_on_home() {
        let request = |tool: &str| {
            asked(TracePayload::Permission {
                request_id: "r1".to_owned(),
                tool: tool.to_owned(),
                detail: "npm install".to_owned(),
                asked: None,
                decision: None,
                settled: None,
            })
        };
        let command = request("Bash");
        assert_eq!(command.title, "Wants to install the project's packages");
        assert_eq!(command.command.as_deref(), Some("npm install"));
        assert_eq!((command.choice, command.grant), (None, None));
        let plan = request(PLAN_TOOL);
        assert_eq!(
            (plan.title.as_str(), plan.command, plan.grant),
            ("Plan ready to read", None, None)
        );
    }

    fn granted(tool: &str, card: Asked) -> bool {
        let wants = asked(TracePayload::Permission {
            request_id: "r1".to_owned(),
            tool: tool.to_owned(),
            detail: card.text.clone(),
            asked: Some(card),
            decision: None,
            settled: None,
        });
        wants.grant.is_some()
    }

    #[test]
    fn only_a_whole_command_that_can_be_undone_is_granted_on_home() {
        let command = |text: &str| Asked::new(AskedKind::Command, text);
        assert!(granted("Bash", command("npm install left-pad")));
        assert!(granted("Bash", command("frobnicate --all")));
        for text in [
            "rm -rf build",
            "git push --force",
            "sudo npm install",
            "rm -rf \"$(pwd)/build\"",
            "git push --force origin `git branch --show-current`",
            "psql shop <<EOF\nDROP TABLE orders;\nEOF",
        ] {
            assert!(!granted("Bash", command(text)), "{text}");
        }
        let mut cut = command("npm test");
        cut.hidden = 1;
        assert!(!granted("Bash", cut), "a part of it is not shown");
        let mut moved = command("npm test");
        moved.in_terminal = true;
        assert!(!granted("Bash", moved), "the terminal asks");
        let noted = command("npm test").noting("It has letters nobody sees");
        assert!(!granted("Bash", noted));
        let change = Asked::new(AskedKind::Change, "-old\n+new");
        assert!(!granted("Edit", change));
    }
}
