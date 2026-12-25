use std::collections::HashMap;

use ade_core::{AgentStatus, Cause, Fact, SessionId, TaskSession, time};
use ade_words::{self as say, Told};
use chrono::{DateTime, TimeDelta, Utc};

use crate::trouble;

const SHARED_FOR: TimeDelta = TimeDelta::minutes(5);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub title: String,
    pub message: String,
    pub urgent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Shared {
    cause: Cause,
    is_over: bool,
    at: DateTime<Utc>,
}

#[derive(Debug, Default)]
pub struct Notifier {
    seen: HashMap<SessionId, (AgentStatus, bool)>,
    shared: HashMap<SessionId, Shared>,
}

fn was_busy(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::Working | AgentStatus::NeedsYou | AgentStatus::GateFailed
    )
}

impl Notifier {
    pub fn session(&mut self, session: &TaskSession) -> Option<Note> {
        self.session_at(session, time::now())
    }

    fn session_at(&mut self, session: &TaskSession, at: DateTime<Utc>) -> Option<Note> {
        let now = session.agent_status;
        let rests = session.waits_for_time(at);
        let is_known = self.is_known_from_another(session, at);
        let known = self.seen.insert(session.id, (now, rests))?;
        let goes_on = session.activity_fact == Some(Fact::Told(Told::Resuming));
        if known == (now, rests) || is_known || goes_on {
            return None;
        }
        let (before, _) = known;
        let said = |fallback: &str| {
            session
                .activity_said()
                .filter(|activity| !activity.is_empty())
                .unwrap_or_else(|| fallback.to_owned())
        };
        let (message, urgent) = match now {
            AgentStatus::NeedsYou => (
                trouble::line(session, at)
                    .or_else(|| session.attention_said())
                    .unwrap_or_else(|| say::notes::needs_you().to_owned()),
                !rests,
            ),
            AgentStatus::GateFailed => (said(say::notes::checks_failed()), true),
            AgentStatus::ReadyForReview if was_busy(before) => {
                (say::notes::ready().to_owned(), false)
            }
            AgentStatus::Idle | AgentStatus::Done if before == AgentStatus::Working => {
                (said(say::notes::finished()), false)
            }
            AgentStatus::Failed if !before.is_ended() => (said(say::notes::agent_stopped()), true),
            _ => return None,
        };
        Some(Note {
            title: session.shown_title().to_owned(),
            message,
            urgent,
        })
    }

    fn is_known_from_another(&mut self, session: &TaskSession, at: DateTime<Utc>) -> bool {
        let before = self.shared.remove(&session.id);
        let Some(trouble) = session
            .trouble
            .as_ref()
            .filter(|trouble| trouble.cause.stops_every_agent())
        else {
            return false;
        };
        let is_over = trouble.is_over_at(at);
        let is_the_same = |known: &Shared| known.cause == trouble.cause && known.is_over == is_over;
        let is_known = self
            .shared
            .values()
            .any(|known| is_the_same(known) && at - known.at < SHARED_FOR);
        let shared = before
            .filter(|before| is_the_same(before))
            .unwrap_or(Shared {
                cause: trouble.cause.clone(),
                is_over,
                at,
            });
        self.shared.insert(session.id, shared);
        is_known
    }

    pub fn forget(&mut self, session: SessionId) {
        self.shared.remove(&session);
        self.seen.remove(&session);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(session: &TaskSession, status: AgentStatus) -> TaskSession {
        let mut next = session.clone();
        next.agent_status = status;
        next
    }

    #[test]
    fn only_a_change_worth_interrupting_for_is_announced() {
        let mut notifier = Notifier::default();
        let mut session = TaskSession::new("Biometric unlock", "", "/work/harbor_app");
        session.agent_status = AgentStatus::Done;
        assert_eq!(notifier.session(&session), None);
        assert_eq!(notifier.session(&at(&session, AgentStatus::Idle)), None);
        assert_eq!(notifier.session(&at(&session, AgentStatus::Working)), None);

        let mut waiting = at(&session, AgentStatus::NeedsYou);
        waiting.attention = Some("Allow Bash: cargo test".to_owned());
        let note = notifier.session(&waiting);
        assert_eq!(
            note,
            Some(Note {
                title: "Biometric unlock".to_owned(),
                message: "Allow Bash: cargo test".to_owned(),
                urgent: true,
            })
        );
        assert_eq!(notifier.session(&waiting), None);
        assert_eq!(notifier.session(&at(&session, AgentStatus::Working)), None);

        let mut idle = at(&session, AgentStatus::Idle);
        idle.activity = Some("All tests pass".to_owned());
        let finished = notifier.session(&idle);
        assert_eq!(
            finished.map(|note| note.message).as_deref(),
            Some("All tests pass")
        );

        notifier.session(&at(&session, AgentStatus::Working));
        let ready = notifier.session(&at(&session, AgentStatus::ReadyForReview));
        assert_eq!(ready.map(|note| note.urgent), Some(false));

        notifier.session(&at(&session, AgentStatus::Working));
        let failed = notifier.session(&at(&session, AgentStatus::GateFailed));
        assert_eq!(failed.map(|note| note.urgent), Some(true));

        notifier.session(&at(&session, AgentStatus::Working));
        let mut again = at(&session, AgentStatus::Idle);
        again.does(Told::Resuming);
        assert_eq!(notifier.session(&again), None, "it goes on by itself");

        notifier.forget(session.id);
        assert_eq!(notifier.session(&waiting), None);
    }

    #[test]
    fn a_notice_never_shows_the_mark() {
        use ade_core::veil::Values;
        use ade_core::{BusEvent, EventBus};

        const MARK: &str = "USTA_LEAK_7f3a9c";
        let bus = EventBus::default();
        let mut heard = bus.queue(|event| matches!(event, BusEvent::Session(_)));
        let folder = std::path::Path::new("/work/harbor_app");
        bus.hides(folder, Values::written_in([format!("API_KEY={MARK}")]));
        let working = at(
            &TaskSession::new("Totals", "", folder),
            AgentStatus::Working,
        );
        let mut waiting = at(&working, AgentStatus::NeedsYou);
        waiting.attention = Some(format!("Allow Bash: curl -H {MARK}"));
        let mut idle = at(&working, AgentStatus::Idle);
        idle.activity = Some(format!("The key is {MARK}"));
        let mut notifier = Notifier::default();
        let mut notes = Vec::new();
        for session in [&working, &waiting, &working, &idle] {
            bus.publish_session(session.clone());
            let Some(BusEvent::Session(told)) = heard.try_recv() else {
                panic!("the session was not heard");
            };
            notes.extend(notifier.session(&told));
        }
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(!format!("{notes:?}").contains("USTA_LEAK"), "{notes:?}");
    }

    #[test]
    fn a_trouble_of_the_whole_account_is_announced_once() {
        use ade_core::{Limit, Trouble};

        let mut notifier = Notifier::default();
        let stopped = |cause: Cause| {
            let working = TaskSession::new("Totals", "", "/work/harbor_app");
            let mut stopped = at(&working, AgentStatus::NeedsYou);
            stopped.trouble = Some(Trouble::new(cause));
            (at(&working, AgentStatus::Working), stopped)
        };
        let limit = || stopped(Cause::Limit(Limit::FiveHour));
        let (first, second, other) = (limit(), limit(), stopped(Cause::Refused));
        for (working, _) in [&first, &second, &other] {
            notifier.session(working);
        }
        let note = notifier.session(&first.1).unwrap();
        assert_eq!(note.message, "Plan limit used up");
        assert_eq!(notifier.session(&second.1), None);
        assert!(notifier.session(&other.1).is_some());

        notifier.session(&first.0);
        notifier.session(&second.0);
        assert!(notifier.session(&second.1).is_some(), "it came anew");
    }

    #[test]
    fn the_same_trouble_hours_later_is_news() {
        use ade_core::Trouble;

        let mut notifier = Notifier::default();
        let start = time::now();
        let stopped = |title: &str| {
            let working = TaskSession::new(title, "", "/work/harbor_app");
            let mut stopped = at(&working, AgentStatus::NeedsYou);
            stopped.trouble = Some(Trouble::new(Cause::Offline));
            (at(&working, AgentStatus::Working), stopped)
        };
        let [first, second, third] = ["Totals", "Docs", "Tests"].map(stopped);
        for (working, _) in [&first, &second, &third] {
            notifier.session_at(working, start);
        }
        let later = |minutes| start + TimeDelta::minutes(minutes);
        assert!(notifier.session_at(&first.1, start).is_some());
        assert!(notifier.session_at(&second.1, later(1)).is_none());
        assert!(notifier.session_at(&first.1, later(170)).is_none());
        assert!(notifier.session_at(&third.1, later(180)).is_some());
    }

    #[test]
    fn a_limit_is_told_quietly_and_its_end_aloud() {
        use ade_core::{Limit, Trouble};

        let mut notifier = Notifier::default();
        let working = TaskSession::new("Totals", "", "/work/harbor_app");
        let mut limited = at(&working, AgentStatus::NeedsYou);
        let resets = time::now() + chrono::TimeDelta::minutes(90);
        let trouble = Trouble::new(Cause::Limit(Limit::FiveHour));
        limited.trouble = Some(trouble.clone().resetting(Some(resets)));
        notifier.session(&at(&working, AgentStatus::Working));
        let told = notifier.session(&limited).unwrap();
        assert!(told.message.starts_with("Limit, resets ") && !told.urgent);
        assert_eq!(notifier.session(&limited), None);

        let passed = time::now() - chrono::TimeDelta::seconds(1);
        limited.trouble = Some(trouble.resetting(Some(passed)));
        let over = notifier.session(&limited).unwrap();
        assert_eq!(
            (over.message.as_str(), over.urgent),
            ("Your limit has reset", true)
        );
    }

    #[test]
    fn an_idle_session_is_not_ready_because_someone_else_edited_its_folder() {
        let session = TaskSession::new("Biometric unlock", "", "/work/harbor_app");
        for (before, announced) in [
            (AgentStatus::Idle, false),
            (AgentStatus::Done, false),
            (AgentStatus::Failed, false),
            (AgentStatus::Working, true),
            (AgentStatus::NeedsYou, true),
            (AgentStatus::GateFailed, true),
        ] {
            let mut notifier = Notifier::default();
            notifier.session(&at(&session, before));
            let note = notifier.session(&at(&session, AgentStatus::ReadyForReview));
            assert_eq!(note.is_some(), announced, "{before:?}");
        }
    }
}
