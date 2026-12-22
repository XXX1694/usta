use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::loans::kill_process;

#[derive(Debug, Default)]
struct Held {
    process: Option<u32>,
    is_cut: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Leash {
    held: Arc<Mutex<Held>>,
}

impl Leash {
    pub(crate) fn cut(&self) {
        let mut held = self.held();
        held.is_cut = true;
        if let Some(process) = held.process.take() {
            kill_process(process);
        }
    }

    pub(crate) fn is_cut(&self) -> bool {
        self.held().is_cut
    }

    pub(crate) fn hold(&self, process: u32) {
        let mut held = self.held();
        if held.is_cut {
            kill_process(process);
        } else {
            held.process = Some(process);
        }
    }

    pub(crate) fn let_go(&self) {
        self.held().process = None;
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
