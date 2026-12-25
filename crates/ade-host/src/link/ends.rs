use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::TerminalId;
use ade_terminal::FarEnd;
use tokio::sync::oneshot;

pub(super) struct Kept {
    pub(super) end: FarEnd,
    pub(super) begins: Option<oneshot::Sender<Result<(), String>>>,
    pub(super) is_told: bool,
}

pub(super) type Ends = Arc<Mutex<HashMap<TerminalId, Kept>>>;

pub(super) fn held(ends: &Ends) -> MutexGuard<'_, HashMap<TerminalId, Kept>> {
    ends.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Kept {
    pub(super) fn ends_because(self, why: &str) {
        match self.begins {
            Some(begins) => drop(begins.send(Err(why.to_owned()))),
            None => self.end.ended(None, None),
        }
    }
}

pub(super) fn end_those(ends: &Ends, why: &str, is_meant: impl Fn(&Kept) -> bool) {
    let mut ends = held(ends);
    let meant = ends.iter().filter(|(_, kept)| is_meant(kept));
    let meant: Vec<TerminalId> = meant.map(|(id, _)| *id).collect();
    for id in meant {
        if let Some(kept) = ends.remove(&id) {
            kept.ends_because(why);
        }
    }
}
