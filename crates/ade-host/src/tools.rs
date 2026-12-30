use std::collections::HashMap;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_bridge::{Answering, Asked, Caller, Card, Stands, Tools};
use ade_core::SessionId;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::outbox::Outbox;
use crate::wire::{ToWindow, ToolAsk, ToolAsked};

const NO_WINDOW: &str = "The Usta window is closed. Devices and the board need it.";
const WINDOW_GONE: &str = "The Usta window was closed before it answered.";
const LONGEST_NAME: Duration = Duration::from_millis(500);
const LONGEST_PLAN: Duration = Duration::from_secs(3);
const LONGEST_CARD: Duration = Duration::from_millis(1_500);
const LONGEST_LOOK: Duration = Duration::from_millis(150);

enum Waits {
    Calls(oneshot::Sender<Value>),
    Looks(SyncSender<Value>),
}

impl Waits {
    fn hears(self, answer: Value) {
        match self {
            Waits::Calls(tell) => drop(tell.send(answer)),
            Waits::Looks(tell) => drop(tell.try_send(answer)),
        }
    }
}

#[derive(Default)]
struct Bench {
    lender: Option<Arc<Outbox>>,
    last: u64,
    waiting: HashMap<u64, Waits>,
}

#[derive(Default)]
pub(crate) struct FarTools(Mutex<Bench>);

fn closed(words: &str) -> Value {
    json!({ "text": words, "failed": true })
}

impl FarTools {
    fn bench(&self) -> MutexGuard<'_, Bench> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn are_lent_by(&self, window: &Arc<Outbox>) {
        let mut bench = self.bench();
        let before = bench.lender.replace(Arc::clone(window));
        if before.is_some_and(|before| !Arc::ptr_eq(&before, window)) {
            bench.waiting.clear();
        }
    }

    pub(crate) fn are_taken_back_by(&self, window: &Arc<Outbox>) {
        let mut bench = self.bench();
        if bench
            .lender
            .take_if(|lender| Arc::ptr_eq(lender, window))
            .is_some()
        {
            bench.waiting.clear();
        }
    }

    pub(crate) fn hear(&self, call: u64, answer: Value, from: &Arc<Outbox>) {
        let mut bench = self.bench();
        let lent = bench.lender.as_ref();
        if !lent.is_some_and(|lender| Arc::ptr_eq(lender, from)) {
            return;
        }
        let waits = bench.waiting.remove(&call);
        drop(bench);
        if let Some(waits) = waits {
            waits.hears(answer);
        }
    }

    fn asks(&self, asked: ToolAsked, waits: Option<Waits>) -> Option<u64> {
        let mut bench = self.bench();
        let window = bench.lender.clone()?;
        bench.last += 1;
        let call = bench.last;
        if let Some(waits) = waits {
            bench.waiting.insert(call, waits);
        }
        drop(bench);
        window.say(ToWindow::ToolAsk(ToolAsk { call, asked }));
        Some(call)
    }

    fn looks(&self, asked: ToolAsked, limit: Duration) -> Option<Value> {
        let (tell, told) = sync_channel(1);
        let call = self.asks(asked, Some(Waits::Looks(tell)))?;
        let answer = told.recv_timeout(limit).ok();
        if answer.is_none() {
            self.bench().waiting.remove(&call);
        }
        answer
    }
}

fn word(answer: Option<Value>) -> Option<String> {
    answer?.as_str().map(str::to_owned)
}

impl Tools for FarTools {
    fn call(&self, asked: Asked) -> Answering {
        let (tell, told) = oneshot::channel();
        let is_asked = self.asks(ToolAsked::Call(asked), Some(Waits::Calls(tell)));
        Box::pin(async move {
            match is_asked {
                Some(_) => told.await.unwrap_or_else(|_| closed(WINDOW_GONE)),
                None => closed(NO_WINDOW),
            }
        })
    }

    fn heard(&self, session: SessionId, tool_use: &str, by: Caller) {
        let tool_use = tool_use.to_owned();
        self.asks(
            ToolAsked::Heard {
                session,
                tool_use,
                by,
            },
            None,
        );
    }

    fn plan_of(&self, session: SessionId, tool: &str, arguments: &Value) -> Option<String> {
        let asked = ToolAsked::PlanOf {
            session,
            tool: tool.to_owned(),
            arguments: arguments.clone(),
        };
        word(self.looks(asked, LONGEST_PLAN))
    }

    fn stands(&self, card: &Card) -> bool {
        let asked = ToolAsked::Stands(card.clone());
        if card.stands == Stands::Left {
            return self.asks(asked, None).is_some();
        }
        let answer = self.looks(asked, LONGEST_CARD);
        answer.and_then(|answer| answer.as_bool()).unwrap_or(false)
    }

    fn names(&self, asked: &Asked) -> Option<String> {
        word(self.looks(ToolAsked::Names(asked.clone()), LONGEST_NAME))
    }

    fn types_a_password(&self, session: SessionId, arguments: &Value) -> bool {
        let asked = ToolAsked::TypesAPassword {
            session,
            arguments: arguments.clone(),
        };
        let answer = self.looks(asked, LONGEST_LOOK);
        answer.and_then(|answer| answer.as_bool()).unwrap_or(true)
    }
}

async fn looks(
    tools: Arc<dyn Tools>,
    look: impl FnOnce(&dyn Tools) -> Value + Send + 'static,
) -> Option<Value> {
    let looked = tokio::task::spawn_blocking(move || look(&*tools));
    looked.await.ok()
}

pub(crate) async fn answered(tools: Arc<dyn Tools>, asked: ToolAsked) -> Option<Value> {
    match asked {
        ToolAsked::Call(asked) => Some(tools.call(asked).await),
        ToolAsked::Heard {
            session,
            tool_use,
            by,
        } => {
            tools.heard(session, &tool_use, by);
            None
        }
        ToolAsked::PlanOf {
            session,
            tool,
            arguments,
        } => {
            let plan = move |tools: &dyn Tools| json!(tools.plan_of(session, &tool, &arguments));
            looks(tools, plan).await
        }
        ToolAsked::Stands(card) => looks(tools, move |tools| json!(tools.stands(&card))).await,
        ToolAsked::Names(asked) => looks(tools, move |tools| json!(tools.names(&asked))).await,
        ToolAsked::TypesAPassword { session, arguments } => {
            let types = move |tools: &dyn Tools| json!(tools.types_a_password(session, &arguments));
            looks(tools, types).await
        }
    }
}
