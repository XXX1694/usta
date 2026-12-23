use std::collections::HashMap;

use ade_core::{AgentStatus, Cause, SessionId, TaskSession, time};

use crate::trouble;

const NEEDS_YOU: &str = "Needs you";
const GATE_FAILED: &str = "Checks failed";
const READY: &str = "Ready for review";
const FINISHED: &str = "Finished";
const FAILED: &str = "The agent stopped";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub title: String,
    pub message: String,
    pub urgent: bool,
}

#[derive(Debug, Default)]
pub struct Notifier {
    seen: HashMap<SessionId, (AgentStatus, bool)>,
    shared: HashMap<SessionId, (Cause, bool)>,
}

fn was_busy(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::Working | AgentStatus::NeedsYou | AgentStatus::GateFailed
    )
}

impl Notifier {
    pub fn session(&mut self, session: &TaskSession) -> Option<Note> {
        let now = session.agent_status;
        let rests = session.waits_for_time(time::now());
        let is_known = self.is_known_from_another(session);
        let known = self.seen.insert(session.id, (now, rests))?;
        if known == (now, rests) || is_known {
            return None;
        }
        let (before, _) = known;
        let said = |fallback: &str| {
            session
                .activity
                .clone()
                .filter(|activity| !activity.is_empty())
                .unwrap_or_else(|| fallback.to_owned())
        };
        let (message, urgent) = match now {
            AgentStatus::NeedsYou => (
                trouble::line(session, time::now())
                    .or_else(|| session.attention.clone())
                    .unwrap_or_else(|| NEEDS_YOU.to_owned()),
                !rests,
            ),
            AgentStatus::GateFailed => (said(GATE_FAILED), true),
            AgentStatus::ReadyForReview if was_busy(before) => (READY.to_owned(), false),
            AgentStatus::Idle | AgentStatus::Done if before == AgentStatus::Working => {
                (said(FINISHED), false)
            }
            AgentStatus::Failed if !before.is_ended() => (said(FAILED), true),
            _ => return None,
        };
        Some(Note {
            title: session.title.clone(),
            message,
            urgent,
        })
    }

    fn is_known_from_another(&mut self, session: &TaskSession) -> bool {
        self.shared.remove(&session.id);
        let shared = session
            .trouble
            .as_ref()
            .filter(|trouble| trouble.cause.stops_every_agent())
            .map(|trouble| (trouble.cause.clone(), trouble.is_over_at(time::now())));
        let Some(cause) = shared else {
            return false;
        };
        let is_known = self.shared.values().any(|known| *known == cause);
        self.shared.insert(session.id, cause);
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

        notifier.forget(session.id);
        assert_eq!(notifier.session(&waiting), None);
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
