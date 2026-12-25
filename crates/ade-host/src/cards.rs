use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{BusEvent, EventBus, Listening, TraceEvent, TracePayload};

type Open = Arc<Mutex<BTreeMap<String, Arc<TraceEvent>>>>;

pub(crate) struct Cards {
    open: Open,
    _hears: Listening,
}

fn held(open: &Open) -> MutexGuard<'_, BTreeMap<String, Arc<TraceEvent>>> {
    open.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn number_of(row: &TraceEvent) -> Option<(&str, bool)> {
    match &row.payload {
        TracePayload::Permission {
            request_id,
            decision,
            ..
        } => Some((request_id, decision.is_none())),
        TracePayload::Question {
            request_id, answer, ..
        } => Some((request_id, answer.is_none())),
        _ => None,
    }
}

impl Cards {
    pub(crate) fn on(bus: &EventBus) -> Self {
        let open = Open::default();
        let known = Arc::clone(&open);
        let hears = bus.listen(move |event| {
            let row = match event {
                BusEvent::Trace(row) => row,
                BusEvent::SessionDeleted(gone) => {
                    return held(&known).retain(|_, card| card.session_id != *gone);
                }
                _ => return,
            };
            match number_of(row) {
                Some((number, true)) => {
                    held(&known).insert(number.to_owned(), Arc::clone(row));
                }
                Some((number, false)) => {
                    held(&known).remove(number);
                }
                None => {}
            }
        });
        Self {
            open,
            _hears: hears,
        }
    }

    pub(crate) fn are_told(&self, mut tell: impl FnMut(Arc<TraceEvent>)) {
        let open = held(&self.open);
        open.values().for_each(|card| tell(Arc::clone(card)));
    }
}
