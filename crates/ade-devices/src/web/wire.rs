use std::io::{Read, Write};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::inbox::{Cast, Inbox};
use crate::error::DeviceError;

const PATIENCE: Duration = Duration::from_secs(20);
const BLOCKED: Duration = Duration::from_millis(250);
const ANSWER_DIALOG: &str = "Page.handleJavaScriptDialog";
const CHUNK: usize = 64 * 1024;
const FIRST: u32 = 1;
const FIRST_UNANSWERED: u32 = 1 << 30;

struct Answer {
    id: u32,
    result: Result<Value, String>,
}

pub(crate) enum Heard {
    Cast(Cast),
    Crashed,
    Closed,
}

type Listener = Box<dyn Fn(Heard) + Send>;

pub(crate) struct Pen {
    commands: Mutex<Box<dyn Write + Send>>,
    asked: AtomicU32,
    told: AtomicU32,
}

impl Pen {
    pub(crate) fn tell(
        &self,
        session: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<(), DeviceError> {
        let id = self.told.fetch_add(1, Ordering::Relaxed);
        self.write(id | FIRST_UNANSWERED, session, method, params)
    }

    fn ask(&self, session: Option<&str>, method: &str, params: Value) -> Result<u32, DeviceError> {
        let id = self.asked.fetch_add(1, Ordering::Relaxed);
        self.write(id, session, method, params)?;
        Ok(id)
    }

    fn write(
        &self,
        id: u32,
        session: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<(), DeviceError> {
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            message["sessionId"] = Value::String(session.to_owned());
        }
        let mut bytes = serde_json::to_vec(&message)
            .map_err(|error| DeviceError::Protocol(error.to_string()))?;
        bytes.push(0);
        let mut commands = self.commands.lock().unwrap_or_else(PoisonError::into_inner);
        commands
            .write_all(&bytes)
            .and_then(|()| commands.flush())
            .map_err(|_| gone())
    }
}

pub(crate) struct Wire {
    pen: Arc<Pen>,
    answers: Receiver<Answer>,
    inbox: Arc<Mutex<Inbox>>,
    listener: Arc<Mutex<Option<Listener>>>,
}

impl Wire {
    pub(crate) fn over(
        answers: impl Read + Send + 'static,
        commands: impl Write + Send + 'static,
    ) -> Self {
        let (heard, waiting) = mpsc::channel();
        let inbox = Arc::new(Mutex::new(Inbox::default()));
        let listener = Arc::new(Mutex::new(None));
        let desk = Desk {
            answers: heard,
            inbox: Arc::clone(&inbox),
            listener: Arc::clone(&listener),
        };
        thread::spawn(move || desk.listen(answers));
        Self {
            pen: Arc::new(Pen {
                commands: Mutex::new(Box::new(commands)),
                asked: AtomicU32::new(FIRST),
                told: AtomicU32::new(FIRST),
            }),
            answers: waiting,
            inbox,
            listener,
        }
    }

    pub(crate) fn pen(&self) -> Arc<Pen> {
        Arc::clone(&self.pen)
    }

    pub(crate) fn shared_inbox(&self) -> Arc<Mutex<Inbox>> {
        Arc::clone(&self.inbox)
    }

    pub(crate) fn overheard_by(&self, listener: impl Fn(Heard) + Send + 'static) {
        *opened(&self.listener) = Some(Box::new(listener));
    }

    pub(crate) fn inbox(&self) -> MutexGuard<'_, Inbox> {
        opened(&self.inbox)
    }

    pub(crate) fn call(
        &mut self,
        session: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<Value, DeviceError> {
        let id = self.pen.ask(session, method, params)?;
        let deadline = Instant::now() + PATIENCE;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.answers.recv_timeout(left.min(BLOCKED)) {
                Ok(answer) if answer.id == id => {
                    return answer.result.map_err(DeviceError::Protocol);
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) if left.is_zero() => {
                    return Err(DeviceError::TimedOut(method.to_owned()));
                }
                Err(RecvTimeoutError::Timeout) => {
                    if session.is_some() && method != ANSWER_DIALOG {
                        self.answer_dialog(session)?;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return Err(gone()),
            }
        }
    }

    pub(crate) fn answer_dialog(&mut self, session: Option<&str>) -> Result<(), DeviceError> {
        answer_dialog(&self.inbox, &self.pen, session)
    }
}

pub(crate) fn answer_dialog(
    inbox: &Mutex<Inbox>,
    pen: &Pen,
    session: Option<&str>,
) -> Result<(), DeviceError> {
    let Some(dialog) = opened(inbox).dialog.take() else {
        return Ok(());
    };
    pen.tell(session, ANSWER_DIALOG, json!({ "accept": dialog.leaving }))
}

fn gone() -> DeviceError {
    DeviceError::Protocol("the browser has closed".to_owned())
}

fn opened<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Desk {
    answers: Sender<Answer>,
    inbox: Arc<Mutex<Inbox>>,
    listener: Arc<Mutex<Option<Listener>>>,
}

impl Desk {
    fn listen(&self, mut answers: impl Read) {
        let mut unread: Vec<u8> = Vec::new();
        let mut searched = 0;
        let mut chunk = vec![0; CHUNK];
        loop {
            match answers.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(count) => unread.extend_from_slice(&chunk[..count]),
            }
            while let Some(end) = unread[searched..].iter().position(|byte| *byte == 0) {
                let message: Vec<u8> = unread.drain(..=searched + end).collect();
                searched = 0;
                if let Ok(value) = serde_json::from_slice::<Value>(&message[..message.len() - 1]) {
                    self.route(value);
                }
            }
            searched = unread.len();
        }
        opened(&self.inbox).closed = true;
        self.pass_on(Heard::Closed);
    }

    fn route(&self, mut message: Value) {
        if let Some(id) = message["id"].as_u64() {
            let result = match message.get("error") {
                Some(error) => Err(error["message"]
                    .as_str()
                    .unwrap_or("unknown error")
                    .to_owned()),
                None => Ok(message["result"].take()),
            };
            match u32::try_from(id) {
                Ok(id) if id < FIRST_UNANSWERED => {
                    let _ = self.answers.send(Answer { id, result });
                }
                _ => {
                    if let Err(error) = result {
                        tracing::debug!(error, "the browser refused what the live page asked");
                    }
                }
            }
            return;
        }
        let method = message["method"].as_str().unwrap_or_default().to_owned();
        if let Some(cast) = Cast::of(&method, &mut message["params"]) {
            return self.pass_on(Heard::Cast(cast));
        }
        let crashed = {
            let mut inbox = opened(&self.inbox);
            let before = inbox.crashed;
            inbox.take_in(&method, &message["params"]);
            inbox.crashed && !before
        };
        if crashed {
            self.pass_on(Heard::Crashed);
        }
    }

    fn pass_on(&self, heard: Heard) {
        if let Some(listener) = opened(&self.listener).as_ref() {
            listener(heard);
        }
    }
}
