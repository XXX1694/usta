use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use ade_core::guard::{self, Guard};
use ade_core::strangers::Strangers;
use ade_core::wish::{Place, Wish};
use ade_core::{BusEvent, EventBus, Listening, SessionId};
use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::Notify;

use crate::agent::Agent;
use crate::denial::asked;
use crate::describe::guard_of;
use crate::event::{HookEvent, HookKind};
use crate::foreign::does_more_than_read;
use crate::{orchestrator_guard, window_guard};

const MEETS_IT_WITHIN: Duration = Duration::from_secs(1);

#[derive(Clone)]
struct Duty {
    hands_over: bool,
    own_branch: Option<String>,
    folder: PathBuf,
    strangers: Option<Strangers>,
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

    async fn duty(&self, session: SessionId) -> Option<Duty> {
        let known = async {
            loop {
                let met = self.duties.met.notified();
                let mut met = pin!(met);
                met.as_mut().enable();
                if let Some(duty) = self.duties.of(session) {
                    return duty;
                }
                met.await;
            }
        };
        let told = tokio::time::timeout(MEETS_IT_WITHIN, known).await;
        if told.is_err() {
            tracing::warn!(%session, "a guard does not know this session and lets it pass");
        }
        told.ok()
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
        let duty = self.duty(session).await;
        duty.is_some_and(|duty| duty.hands_over).then_some(ban)
    }

    pub(crate) async fn question(&self, session: SessionId, event: &HookEvent) -> Option<Value> {
        let HookKind::PreToolUse(call) = &event.kind else {
            return None;
        };
        let (tool, input) = (&call.tool_name, &call.tool_input);
        let Some(duty) = self.duty(session).await else {
            let guard = guard_of(tool, input, Place::default());
            return reason(guard, None).map(|reason| asked(&reason));
        };
        let at = event.common.cwd.as_deref();
        let real = duty.real_folder(at).await;
        let place = Place {
            folder: Some(real.as_deref().unwrap_or(&duty.folder)),
            at,
            own_branch: duty.own_branch.as_deref(),
        };
        let strangers = duty.strangers.as_ref();
        let strangers = strangers.filter(|_| does_more_than_read(tool, input, place));
        let reason = reason(guard_of(tool, input, place), strangers);
        reason.map(|reason| asked(&reason))
    }
}

fn reason(guard: Option<Guard>, strangers: Option<&Strangers>) -> Option<String> {
    let wants = guard.map(|guard| format!("{}.", Wish::from(guard.act).wants()));
    let said: Vec<String> = wants
        .into_iter()
        .chain(strangers.map(Strangers::said))
        .collect();
    let too = ade_words::cards::asks_in_auto_too();
    (!said.is_empty()).then(|| format!("{} {too}", said.join(" ")))
}

impl Duty {
    async fn real_folder(&self, at: Option<&Path>) -> Option<PathBuf> {
        let at = at.filter(|at| !at.starts_with(&self.folder))?;
        let real = tokio::fs::canonicalize(&self.folder).await.ok()?;
        at.starts_with(&real).then_some(real)
    }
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
                own_branch: guard::own_branch(session).map(str::to_owned),
                folder: session.project_root.clone(),
                strangers: session.strangers.clone().filter(Strangers::are_watched),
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
