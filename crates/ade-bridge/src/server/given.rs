use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::SessionId;

use super::Shared;

type Known = HashMap<SessionId, Vec<String>>;

#[derive(Clone, Default)]
pub(crate) struct Given(Arc<Mutex<Known>>);

impl Given {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shared {
    pub(crate) fn gives(&self, session: SessionId, what: String) {
        self.given.known().entry(session).or_default().push(what);
    }

    pub(crate) fn takes_back(&self, session: SessionId) {
        self.given.known().remove(&session);
    }

    pub(super) fn was_given(&self, session: SessionId, what: &str) -> bool {
        let known = self.given.known();
        known
            .get(&session)
            .is_some_and(|given| given.iter().any(|known| known == what))
    }
}
