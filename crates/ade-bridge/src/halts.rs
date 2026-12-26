use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{SessionId, time};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use crate::denial::denied;

struct Halt {
    reason: String,
    stopped_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Default)]
pub struct Halts(Arc<Mutex<HashMap<SessionId, Halt>>>);

impl Halts {
    fn known(&self) -> MutexGuard<'_, HashMap<SessionId, Halt>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn stops(&self, session: SessionId, reason: impl Into<String>) {
        self.known().entry(session).or_insert_with(|| Halt {
            reason: reason.into(),
            stopped_at: None,
        });
    }

    pub fn lets_go_on(&self, session: SessionId) {
        self.known().remove(&session);
    }

    pub(crate) fn begins_a_turn(&self, session: SessionId) {
        self.known()
            .retain(|halted, halt| *halted != session || halt.stopped_at.is_none());
    }

    pub fn holds(&self, session: SessionId) -> bool {
        self.known().contains_key(&session)
    }

    pub fn stopped_at(&self, session: SessionId) -> Option<DateTime<Utc>> {
        self.known().get(&session)?.stopped_at
    }

    pub(crate) fn verdict(&self, session: SessionId) -> Option<Value> {
        let mut known = self.known();
        let halt = known.get_mut(&session)?;
        halt.stopped_at.get_or_insert_with(time::now);
        let mut told = denied(&halt.reason);
        if let Some(told) = told.as_object_mut() {
            told.insert("continue".to_owned(), json!(false));
            told.insert("stopReason".to_owned(), json!(halt.reason));
        }
        Some(told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_halted_agent_is_told_so_at_its_next_tool_until_it_may_go_on() {
        let (halts, session) = (Halts::default(), SessionId::new());
        assert_eq!(halts.verdict(session), None);
        halts.stops(session, "the reserve is kept");
        halts.stops(session, "another reason later");
        assert_eq!(halts.stopped_at(session), None, "no tool was asked for yet");
        let told = halts.verdict(session).unwrap();
        assert_eq!(told["continue"], false);
        assert_eq!(told["stopReason"], "the reserve is kept");
        assert_eq!(told["hookSpecificOutput"]["permissionDecision"], "deny");
        let stopped = halts.stopped_at(session);
        assert!(stopped.is_some());
        halts.verdict(session);
        assert_eq!(halts.stopped_at(session), stopped, "the first one counts");
        assert_eq!(halts.verdict(SessionId::new()), None);
        halts.lets_go_on(session);
        assert_eq!(halts.verdict(session), None);
    }

    #[test]
    fn a_new_turn_is_free_only_if_the_halted_one_was_stopped() {
        let (halts, session) = (Halts::default(), SessionId::new());
        halts.stops(session, "the reserve is kept");
        halts.begins_a_turn(session);
        assert!(halts.verdict(session).is_some(), "it was not stopped yet");
        halts.begins_a_turn(session);
        assert_eq!(halts.verdict(session), None);
    }
}
