use std::collections::HashMap;
use std::pin::pin;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use ade_core::{BusEvent, EventBus, Listening, SessionId};
use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::Notify;

use crate::agent::Agent;
use crate::event::{HookEvent, HookKind};
use crate::halts::Halts;
use crate::{orchestrator_guard, secret_guard, window_guard};

const MEETS_IT_WITHIN: Duration = Duration::from_secs(1);

#[derive(Clone, Copy)]
struct Duty {
    hands_over: bool,
    since: DateTime<Utc>,
}

#[derive(Default)]
struct Duties {
    known: RwLock<HashMap<SessionId, Duty>>,
    met: Notify,
}

pub(crate) struct Guards {
    duties: Arc<Duties>,
    halts: Halts,
    _listening: Listening,
}

impl Guards {
    pub(crate) fn on(bus: &EventBus) -> Self {
        let duties = Arc::new(Duties::default());
        let known = Arc::clone(&duties);
        Self {
            duties,
            halts: Halts::default(),
            _listening: bus.listen(move |event| learn(&known, event)),
        }
    }

    pub(crate) fn heeding(self, halts: Halts) -> Self {
        Self { halts, ..self }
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
        if matches!(event.kind, HookKind::UserPromptSubmit { .. }) {
            self.halts.begins_a_turn(session);
        }
        let HookKind::PreToolUse(call) = &event.kind else {
            return None;
        };
        if let Some(halt) = self.halts.verdict(session) {
            return Some(halt);
        }
        let window = window_guard::verdict(&call.tool_name, &call.tool_input);
        if window.is_some() || !Agent::of(&event.common).is_main() {
            return window;
        }
        let ban = orchestrator_guard::verdict(&call.tool_name, &call.tool_input)?;
        self.hands_over(session).await.then_some(ban)
    }

    pub(crate) async fn question(&self, event: &HookEvent) -> Option<Value> {
        let HookKind::PreToolUse(call) = &event.kind else {
            return None;
        };
        asks_about(event, &call.tool_name, &call.tool_input).await
    }

    pub(crate) async fn would_ask(&self, event: &HookEvent) -> bool {
        match &event.kind {
            HookKind::PermissionRequest {
                tool_name,
                tool_input,
                ..
            } => asks_about(event, tool_name, tool_input).await.is_some(),
            _ => false,
        }
    }
}

async fn asks_about(event: &HookEvent, tool: &str, input: &Value) -> Option<Value> {
    let folder = event.common.cwd.clone()?;
    let (tool, input) = (tool.to_owned(), input.clone());
    let looks = move || secret_guard::verdict(&tool, &input, &folder);
    tokio::task::spawn_blocking(looks).await.ok().flatten()
}

impl Duties {
    fn of(&self, session: SessionId) -> Option<Duty> {
        let known = self.known.read().unwrap_or_else(PoisonError::into_inner);
        known.get(&session).copied()
    }
}

fn learn(duties: &Duties, event: &BusEvent) {
    match event {
        BusEvent::Session(session) => {
            let told = Duty {
                hands_over: session.orchestrates && !session.team_by_size,
                since: session.updated_at,
            };
            let mut known = duties.known.write().unwrap_or_else(PoisonError::into_inner);
            let duty = known.entry(session.id).or_insert(told);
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
