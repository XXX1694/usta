use std::collections::HashMap;
use std::io::{BufReader, BufWriter, Read, Write};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};
use std::thread;
use std::time::Instant;

use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::error::LspError;
use crate::wire;

const NOT_KNOWN: i64 = -32601;
const CANCEL: &str = "$/cancelRequest";

type Heeds = Box<dyn FnOnce(Result<Value, LspError>) + Send>;

pub struct Reply {
    to: Client,
    id: Value,
}

#[derive(Debug, PartialEq)]
pub enum Heard {
    Told { method: String, params: Value },
    Over,
}

#[derive(Default)]
struct Waiting {
    last: i64,
    heeds: HashMap<i64, (Instant, Heeds)>,
    heard_at: Option<Instant>,
    is_over: bool,
}

struct Inner {
    waiting: Mutex<Waiting>,
    out: Mutex<Option<Sender<Vec<u8>>>>,
    queued: Arc<AtomicUsize>,
}

#[derive(Clone)]
pub struct Client(Arc<Inner>);

pub struct Asked {
    id: i64,
    client: Client,
    told: oneshot::Receiver<Result<Value, LspError>>,
    is_told: bool,
}

fn locked<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn writes(out: &Receiver<Vec<u8>>, queued: &AtomicUsize, into: impl Write) {
    let mut into = BufWriter::new(into);
    for body in out {
        if wire::write(&mut into, &body).is_err() {
            return;
        }
        queued.fetch_sub(body.len(), Ordering::Relaxed);
    }
}

impl Reply {
    pub fn gives(self, result: &Value) {
        let told = json!({ "jsonrpc": "2.0", "id": self.id, "result": result });
        self.to.sends(&told);
    }

    pub fn does_not_know(self, method: &str) {
        let error = json!({ "code": NOT_KNOWN, "message": method });
        let told = json!({ "jsonrpc": "2.0", "id": self.id, "error": error });
        self.to.sends(&told);
    }
}

impl Client {
    pub fn over(
        from: impl Read + Send + 'static,
        into: impl Write + Send + 'static,
        answers: impl Fn(&str, &Value, Reply) + Send + 'static,
        hears: impl Fn(Heard) + Send + 'static,
    ) -> Self {
        let (out, to_write) = channel();
        let queued = Arc::new(AtomicUsize::new(0));
        let client = Self(Arc::new(Inner {
            waiting: Mutex::default(),
            out: Mutex::new(Some(out)),
            queued: Arc::clone(&queued),
        }));
        thread::spawn(move || writes(&to_write, &queued, into));
        let reading = client.clone();
        thread::spawn(move || {
            let mut from = BufReader::new(from);
            while let Ok(Some(body)) = wire::read(&mut from) {
                locked(&reading.0.waiting).heard_at = Some(Instant::now());
                match serde_json::from_slice(&body) {
                    Ok(Value::Array(all)) => {
                        for message in all {
                            reading.takes(message, &answers, &hears);
                        }
                    }
                    Ok(message) => reading.takes(message, &answers, &hears),
                    Err(error) => tracing::warn!(%error, "a server said something unreadable"),
                }
            }
            reading.is_over();
            hears(Heard::Over);
        });
        client
    }

    fn takes(
        &self,
        mut message: Value,
        answers: &impl Fn(&str, &Value, Reply),
        hears: &impl Fn(Heard),
    ) {
        let id = message.get("id").filter(|id| !id.is_null()).cloned();
        let method = message.get("method").and_then(Value::as_str);
        let method = method.map(str::to_owned);
        match (method, id) {
            (Some(method), Some(id)) => {
                let params = message.get("params").unwrap_or(&Value::Null);
                let to = self.clone();
                answers(&method, params, Reply { to, id });
            }
            (Some(method), None) => {
                let params = message.get_mut("params").map(Value::take);
                hears(Heard::Told {
                    method,
                    params: params.unwrap_or_default(),
                });
            }
            (None, Some(id)) => {
                let heeds = id
                    .as_i64()
                    .and_then(|id| locked(&self.0.waiting).heeds.remove(&id));
                if let Some((_, heeds)) = heeds {
                    heeds(result_of(&mut message));
                }
            }
            (None, None) => {}
        }
    }

    fn is_over(&self) {
        let heeds = {
            let mut waiting = locked(&self.0.waiting);
            waiting.is_over = true;
            std::mem::take(&mut waiting.heeds)
        };
        self.hangs_up();
        for (_, heeds) in heeds.into_values() {
            heeds(Err(LspError::Gone));
        }
    }

    pub fn hangs_up(&self) {
        locked(&self.0.out).take();
    }

    fn sends(&self, message: &Value) {
        if let Some(out) = &*locked(&self.0.out) {
            let body = message.to_string().into_bytes();
            self.0.queued.fetch_add(body.len(), Ordering::Relaxed);
            out.send(body).ok();
        }
    }

    pub(crate) fn queued(&self) -> usize {
        self.0.queued.load(Ordering::Relaxed)
    }

    pub(crate) fn keeps_waiting_since(&self) -> Option<Instant> {
        let waiting = locked(&self.0.waiting);
        let asked_at = waiting
            .heeds
            .values()
            .map(|(asked_at, _)| *asked_at)
            .min()?;
        Some(
            waiting
                .heard_at
                .map_or(asked_at, |heard_at| heard_at.max(asked_at)),
        )
    }

    pub fn tell(&self, method: &str, params: &Value) {
        self.sends(&json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    pub fn ask_and_heed(
        &self,
        method: &str,
        params: &Value,
        heeds: impl FnOnce(Result<Value, LspError>) + Send + 'static,
    ) -> i64 {
        let heeds: Heeds = Box::new(heeds);
        let (id, refused) = {
            let mut waiting = locked(&self.0.waiting);
            waiting.last += 1;
            let id = waiting.last;
            match waiting.is_over {
                true => (id, Some(heeds)),
                false => {
                    waiting.heeds.insert(id, (Instant::now(), heeds));
                    (id, None)
                }
            }
        };
        if let Some(refused) = refused {
            refused(Err(LspError::Gone));
            return id;
        }
        self.sends(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        id
    }

    pub fn ask(&self, method: &str, params: &Value) -> Asked {
        let (tells, told) = oneshot::channel();
        let id = self.ask_and_heed(method, params, move |answer| {
            tells.send(answer).ok();
        });
        Asked {
            id,
            client: self.clone(),
            told,
            is_told: false,
        }
    }

    fn cancels(&self, id: i64) {
        let was_waited_for = locked(&self.0.waiting).heeds.remove(&id).is_some();
        if was_waited_for {
            self.tell(CANCEL, &json!({ "id": id }));
        }
    }
}

fn result_of(message: &mut Value) -> Result<Value, LspError> {
    let Some(error) = message.get("error").filter(|error| !error.is_null()) else {
        return Ok(message
            .get_mut("result")
            .map(Value::take)
            .unwrap_or_default());
    };
    Err(LspError::Refused {
        code: error.get("code").and_then(Value::as_i64).unwrap_or(0),
        words: error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    })
}

impl Asked {
    pub fn wait(mut self) -> Result<Value, LspError> {
        self.is_told = true;
        let (_, never) = oneshot::channel();
        let told = std::mem::replace(&mut self.told, never);
        told.blocking_recv().unwrap_or(Err(LspError::Gone))
    }
}

impl Future for Asked {
    type Output = Result<Value, LspError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let told = Pin::new(&mut self.told).poll(cx);
        told.map(|told| {
            self.is_told = true;
            told.unwrap_or(Err(LspError::Gone))
        })
    }
}

impl Drop for Asked {
    fn drop(&mut self) {
        if !self.is_told {
            self.client.cancels(self.id);
        }
    }
}
