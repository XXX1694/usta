use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::SessionId;

use super::Shared;
use crate::engine::Calling;

type Known = HashMap<SessionId, Arc<Calling>>;

#[derive(Clone, Default)]
pub(crate) struct Passed(Arc<Mutex<Known>>);

impl Passed {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Shared {
    pub(super) fn passes(&self, session: SessionId, calling: Option<Calling>) {
        if let Some(calling) = calling {
            self.passed.known().insert(session, Arc::new(calling));
        }
    }

    pub(super) fn is_heard_again(&self, session: SessionId) -> Option<Arc<Calling>> {
        self.passed.known().remove(&session)
    }
}
