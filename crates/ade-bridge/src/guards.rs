use std::collections::HashMap;
use std::pin::pin;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use ade_core::guard::{self, Guard};
use ade_core::wish::Wish;
use ade_core::{BusEvent, EventBus, Listening, SessionId};
use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::Notify;

use crate::agent::Agent;
use crate::denial::asked;
use crate::describe::shell_line;
use crate::event::{HookEvent, HookKind};
use crate::{orchestrator_guard, window_guard};

const MEETS_IT_WITHIN: Duration = Duration::from_secs(1);

#[derive(Clone)]
struct Duty {
    hands_over: bool,
    own_branch: Option<String>,
    since: DateTime<Utc>,
}

#[derive(Default)]
struct Duties {
    known: RwLock<HashMap<SessionId, Duty>>,
    met: Notify,
}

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

    async fn hands_over(&self, session: SessionId) -> bool {
        let known = async {
            loop {
                let met = self.duties.met.notified();
                let mut met = pin!(met);
                met.as_mut().enable();
                if let Some(duty) = self.duties.of(session) {
                    return duty.hands_over;
                }
                met.await;
            }
        };
        let told = tokio::time::timeout(MEETS_IT_WITHIN, known).await;
        told.unwrap_or_else(|_| {
            tracing::warn!(%session, "a guard does not know this session and lets it pass");
            false
        })
    }

    pub(crate) async fn refusal(&self, session: SessionId, event: &HookEvent) -> Option<Value> {
        let HookKind::PreToolUse(call) = &event.kind else {
            return None;
        };
        let window = window_guard::verdict(&call.tool_input);
        if window.is_some() || !Agent::of(&event.common).is_main() {
            return window;
        }
        let ban = orchestrator_guard::verdict(&call.tool_name, &call.tool_input)?;
        self.hands_over(session).await.then_some(ban)
    }

    pub(crate) fn question(&self, session: SessionId, event: &HookEvent) -> Option<Value> {
        let HookKind::PreToolUse(call) = &event.kind else {
            return None;
        };
        let command = shell_line(&call.tool_input).filter(|_| guard::is_on())?;
        let duty = self.duties.of(session);
        let own_branch = duty.as_ref().and_then(|duty| duty.own_branch.as_deref());
        let found = guard::asks(command, own_branch)?;
        Some(asked(&reason(found)))
    }
}

fn reason(guard: Guard) -> String {
    let wants = Wish::from(guard.act).wants();
    format!("{wants}. {}", ade_words::cards::asks_in_auto_too())
}

impl Duties {
    fn of(&self, session: SessionId) -> Option<Duty> {
        let known = self.known.read().unwrap_or_else(PoisonError::into_inner);
        known.get(&session).cloned()
    }
}

fn learn(duties: &Duties, event: &BusEvent) {
    match event {
        BusEvent::Session(session) => {
            let told = Duty {
                hands_over: session.orchestrates && !session.team_by_size,
                own_branch: session.branch.clone().filter(|_| session.slot.is_some()),
                since: session.updated_at,
            };
            let mut known = duties.known.write().unwrap_or_else(PoisonError::into_inner);
            let duty = known.entry(session.id).or_insert_with(|| told.clone());
            if told.since >= duty.since {
                *duty = told;
            }
            drop(known);
            duties.met.notify_waiters();
        }
        BusEvent::SessionDeleted(id) => {
            let mut known = duties.known.write().unwrap_or_else(PoisonError::into_inner);
            known.remove(id);
        }
        _ => {}
    }
}
