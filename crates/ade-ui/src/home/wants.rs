use ade_core::asked::revealed;
use ade_core::{EventId, TimelineItem, TraceEvent, TracePayload, Wish};
use ade_words as say;

use super::Entry;
use crate::cockpit::CockpitState;

const PLAN_TOOL: &str = "ExitPlanMode";
const MOST_OPTIONS: usize = 6;
const LONGEST: usize = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Choice {
    pub(super) card: EventId,
    pub(super) request: String,
    pub(super) options: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Wants {
    pub(super) title: String,
    pub(super) command: Option<String>,
    pub(super) choice: Option<Choice>,
}

impl Wants {
    fn said(title: String) -> Self {
        Self {
            title,
            command: None,
            choice: None,
        }
    }

    fn of_event(event: &TraceEvent, wish: &str) -> Option<Self> {
        match &event.payload {
            TracePayload::Question {
                request_id,
                question,
                options,
                ..
            } => {
                let options: Vec<String> = options
                    .iter()
                    .map(|option| revealed(option).into_owned())
                    .collect();
                let length = options.iter().map(String::len).sum::<usize>() + question.len();
                let fits = !options.is_empty() && options.len() <= MOST_OPTIONS;
                Some(Self {
                    title: revealed(question.trim()).into_owned(),
                    command: None,
                    choice: (fits && length <= LONGEST).then(|| Choice {
                        card: event.id,
                        request: request_id.clone(),
                        options,
                    }),
                })
            }
            TracePayload::Permission { tool, .. } if tool == PLAN_TOOL => {
                Some(Self::said(say::signal::plan_ready().to_owned()))
            }
            TracePayload::Permission { detail, asked, .. } => {
                let text = asked
                    .as_ref()
                    .map_or(detail.as_str(), |asked| asked.shown());
                let text = revealed(text.trim()).into_owned();
                Some(Self {
                    title: asked
                        .as_ref()
                        .and_then(|asked| asked.wish.as_ref())
                        .map_or_else(|| wish.to_owned(), Wish::wants),
                    command: (!text.is_empty()).then_some(text),
                    choice: None,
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
        let wish = wish.unwrap_or_else(|| say::signal::wait_for_you().to_owned());
        let asked = open.and_then(|item| match item {
            TimelineItem::Permission(event) | TimelineItem::Question(event) => {
                Self::of_event(event, &wish)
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
        Wants::of_event(&event.with_payload(payload), "Wants to install packages").unwrap()
    }

    fn question(options: Vec<String>) -> Wants {
        asked(TracePayload::Question {
            request_id: "r1".to_owned(),
            question: "Which port?".to_owned(),
            options,
            answer: None,
        })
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
        card.wish = Some(ade_core::wish::of(text));
        let wants = asked(TracePayload::Permission {
            request_id: "r1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "npm install left-pad".to_owned(),
            asked: Some(card),
            decision: None,
        });
        assert_eq!(
            wants.title,
            "Wants to install a package and run other commands"
        );
    }

    #[test]
    fn a_request_is_shown_and_never_answered_on_home() {
        let request = |tool: &str| {
            asked(TracePayload::Permission {
                request_id: "r1".to_owned(),
                tool: tool.to_owned(),
                detail: "npm install".to_owned(),
                asked: None,
                decision: None,
            })
        };
        let command = request("Bash");
        assert_eq!(command.title, "Wants to install packages");
        assert_eq!(command.command.as_deref(), Some("npm install"));
        assert_eq!(command.choice, None);
        let plan = request(PLAN_TOOL);
        assert_eq!(
            (plan.title.as_str(), plan.command),
            ("Plan ready to read", None)
        );
    }
}
