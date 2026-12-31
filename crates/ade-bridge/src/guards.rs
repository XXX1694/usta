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
use crate::denial::{asks_first, denied};
use crate::describe::guard_of;
use crate::engine::{Calling, Neighbours, a_call_begins};
use crate::event::{HookEvent, HookKind};
use crate::foreign::does_more_than_read;
use crate::halts::Halts;
use crate::phone_guard::Sockets;
use crate::{orchestrator_guard, phone_guard, secret_guard, window_guard};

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
    halts: Halts,
    neighbours: Neighbours,
    sockets: Sockets,
    _listening: Listening,
}

impl Guards {
    pub(crate) fn on(bus: &EventBus) -> Self {
        let duties = Arc::new(Duties::default());
        let known = Arc::clone(&duties);
        Self {
            duties,
            halts: Halts::default(),
            neighbours: Neighbours::default(),
            sockets: Sockets::of_this_mac(),
            _listening: bus.listen(move |event| learn(&known, event)),
        }
    }

    pub(crate) fn heeding(self, halts: Halts) -> Self {
        Self { halts, ..self }
    }

    pub(crate) fn beside(self, neighbours: Neighbours) -> Self {
        Self { neighbours, ..self }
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

    pub(crate) async fn verdict(&self, session: SessionId, event: &HookEvent) -> Verdict {
        if matches!(event.kind, HookKind::UserPromptSubmit { .. }) {
            self.halts.begins_a_turn(session);
        }
        let HookKind::PreToolUse(call) = &event.kind else {
            return Verdict::default();
        };
        if let Some(halt) = self.halts.verdict(session) {
            return Verdict::refuses(halt);
        }
        if let Some(ban) = window_guard::verdict(&call.tool_input) {
            return Verdict::refuses(ban);
        }
        if let Some(ban) = phone_guard::verdict(&call.tool_input, &self.sockets).await {
            return Verdict::refuses(ban);
        }
        let calling = match a_call_begins(&self.neighbours, session).await {
            Ok(calling) => calling,
            Err(files_go_back) => return Verdict::refuses(denied(files_go_back)),
        };
        let duty = self.duty(session).await;
        let hands_over = duty.as_ref().is_some_and(|duty| duty.hands_over);
        if hands_over && Agent::of(&event.common).is_main() {
            let ban = orchestrator_guard::verdict(&call.tool_name, &call.tool_input);
            if let Some(ban) = ban {
                return Verdict::refuses(ban);
            }
        }
        Verdict {
            refusal: None,
            question: question(duty.as_ref(), event, &call.tool_name, &call.tool_input).await,
            calling,
        }
    }

    pub(crate) async fn would_ask(&self, session: SessionId, event: &HookEvent) -> bool {
        let HookKind::PermissionRequest {
            tool_name,
            tool_input,
            ..
        } = &event.kind
        else {
            return false;
        };
        let duty = self.duty(session).await;
        let asked = question(duty.as_ref(), event, tool_name, tool_input).await;
        asked.is_some()
    }
}

async fn question(
    duty: Option<&Duty>,
    event: &HookEvent,
    tool: &str,
    input: &Value,
) -> Option<Value> {
    let reason = match duty {
        Some(duty) => duty.asks(event, tool, input).await,
        None => reason(guard_of(tool, input, Place::default()), None),
    };
    let secret = commits_a_secret(event, tool, input).await;
    let secret = secret.map(ade_words::wish::commits_a_secret);
    let said: Vec<String> = secret.into_iter().chain(reason).collect();
    (!said.is_empty()).then(|| asks_first(&said.join(" ")))
}

#[derive(Default)]
pub(crate) struct Verdict {
    pub(crate) refusal: Option<Value>,
    pub(crate) question: Option<Value>,
    pub(crate) calling: Option<Calling>,
}

impl Verdict {
    fn refuses(ban: Value) -> Self {
        Self {
            refusal: Some(ban),
            ..Self::default()
        }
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
    async fn asks(&self, event: &HookEvent, tool: &str, input: &Value) -> Option<String> {
        let at = event.common.cwd.as_deref();
        let real = self.real_folder(at).await;
        let place = Place {
            folder: Some(real.as_deref().unwrap_or(&self.folder)),
            at,
            own_branch: self.own_branch.as_deref(),
        };
        let strangers = self.strangers.as_ref();
        let strangers = strangers.filter(|_| does_more_than_read(tool, input, place));
        reason(guard_of(tool, input, place), strangers)
    }

    async fn real_folder(&self, at: Option<&Path>) -> Option<PathBuf> {
        let at = at.filter(|at| !at.starts_with(&self.folder))?;
        let real = tokio::fs::canonicalize(&self.folder).await.ok()?;
        at.starts_with(&real).then_some(real)
    }
}

pub(crate) async fn commits_a_secret(
    event: &HookEvent,
    tool: &str,
    input: &Value,
) -> Option<String> {
    let folder = event.common.cwd.clone()?;
    let (tool, input) = (tool.to_owned(), input.clone());
    let looks = move || secret_guard::private_file(&tool, &input, &folder);
    tokio::task::spawn_blocking(looks).await.ok().flatten()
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
