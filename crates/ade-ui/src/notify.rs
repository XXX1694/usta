use std::collections::HashMap;

use ade_core::{AgentStatus, SessionId, TaskSession, time};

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
    seen: HashMap<SessionId, AgentStatus>,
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
        let before = self.seen.insert(session.id, now)?;
        if before == now {
            return None;
        }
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
                true,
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

    pub fn forget(&mut self, session: SessionId) {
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
