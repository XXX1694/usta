use std::sync::Arc;

use super::Timeline;
use crate::session::GateStatus;
use crate::trace::{TraceEvent, TracePayload};

struct Known<'a> {
    check: &'a str,
    status: GateStatus,
    turned: Option<&'a Arc<TraceEvent>>,
}

impl Timeline {
    pub fn recovered(&self) -> Option<Arc<TraceEvent>> {
        let mut all: Vec<Known> = Vec::new();
        for event in self.checks() {
            let TracePayload::Gate { check, status, .. } = &event.payload else {
                continue;
            };
            if !matches!(status, GateStatus::Passed | GateStatus::Failed) {
                continue;
            }
            let Some(known) = all.iter_mut().find(|known| known.check == check) else {
                all.push(Known {
                    check,
                    status: *status,
                    turned: None,
                });
                continue;
            };
            known.turned = match (known.status, *status) {
                (GateStatus::Failed, GateStatus::Passed) => Some(event),
                (GateStatus::Passed, GateStatus::Passed) => known.turned,
                _ => None,
            };
            known.status = *status;
        }
        if all.iter().any(|known| known.status != GateStatus::Passed) {
            return None;
        }
        let turned = all.iter().filter_map(|known| known.turned);
        turned.max_by_key(|event| event.started_at).cloned()
    }
}
