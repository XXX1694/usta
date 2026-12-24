use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use ade_core::{BusEvent, EventBus, Listening, SessionId};
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::agent::Agent;
use crate::event::{HookEvent, HookKind};
use crate::{orchestrator_guard, window_guard};

#[derive(Clone, Copy)]
struct Duty {
    hands_over: bool,
    since: DateTime<Utc>,
}

type Duties = RwLock<HashMap<SessionId, Duty>>;

pub(crate) struct Guards {
    duties: Arc<Duties>,
    _listening: Listening,
}

impl Guards {
    pub(crate) fn on(bus: &EventBus) -> Self {
        let duties = Arc::new(Duties::default());
        let known = Arc::clone(&duties);
        Self {
            duties,
            _listening: bus.listen(move |event| learn(&known, event)),
        }
    }

    fn hands_over(&self, session: SessionId) -> bool {
        let duties = self.duties.read().unwrap_or_else(PoisonError::into_inner);
        duties.get(&session).is_some_and(|duty| duty.hands_over)
    }

    pub(crate) fn refusal(&self, session: SessionId, event: &HookEvent) -> Option<Value> {
        let HookKind::PreToolUse(call) = &event.kind else {
            return None;
        };
        window_guard::verdict(&call.tool_name, &call.tool_input).or_else(|| {
            let is_bound = self.hands_over(session) && Agent::of(&event.common).is_main();
            is_bound
                .then(|| orchestrator_guard::verdict(&call.tool_name, &call.tool_input))
                .flatten()
        })
    }
}

fn learn(duties: &Duties, event: &BusEvent) {
    match event {
        BusEvent::Session(session) => {
            let told = Duty {
                hands_over: session.orchestrates && !session.team_by_size,
                since: session.updated_at,
            };
            let mut duties = duties.write().unwrap_or_else(PoisonError::into_inner);
            let known = duties.entry(session.id).or_insert(told);
            if told.since >= known.since {
                *known = told;
            }
        }
        BusEvent::SessionDeleted(id) => {
            let mut duties = duties.write().unwrap_or_else(PoisonError::into_inner);
            duties.remove(id);
        }
        _ => {}
    }
}
