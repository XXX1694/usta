use std::io::{Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::inbox::Inbox;
use crate::error::DeviceError;

const PATIENCE: Duration = Duration::from_secs(20);
const BLOCKED: Duration = Duration::from_millis(250);
const ANSWER_DIALOG: &str = "Page.handleJavaScriptDialog";
const CHUNK: usize = 64 * 1024;

struct Answer {
    id: u64,
    result: Result<Value, String>,
}

pub(crate) struct Wire {
    commands: Box<dyn Write + Send>,
    answers: Receiver<Answer>,
    inbox: Arc<Mutex<Inbox>>,
    last: u64,
}

impl Wire {
    pub(crate) fn over(
        answers: impl Read + Send + 'static,
        commands: impl Write + Send + 'static,
    ) -> Self {
        let (heard, waiting) = mpsc::channel();
        let inbox = Arc::new(Mutex::new(Inbox::default()));
        let shared = Arc::clone(&inbox);
        thread::spawn(move || listen(answers, &heard, &shared));
        Self {
            commands: Box::new(commands),
            answers: waiting,
            inbox,
            last: 0,
        }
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
        let id = self.send(session, method, params)?;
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
        let Some(dialog) = self.inbox().dialog.take() else {
            return Ok(());
        };
        let answer = json!({ "accept": dialog.leaving });
        self.send(session, ANSWER_DIALOG, answer)?;
        Ok(())
    }

    fn send(
        &mut self,
        session: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<u64, DeviceError> {
        self.last += 1;
        let id = self.last;
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            message["sessionId"] = Value::String(session.to_owned());
        }
        let mut bytes = serde_json::to_vec(&message)
            .map_err(|error| DeviceError::Protocol(error.to_string()))?;
        bytes.push(0);
        self.commands
            .write_all(&bytes)
            .and_then(|()| self.commands.flush())
            .map_err(|_| gone())?;
        Ok(id)
    }
}

fn gone() -> DeviceError {
    DeviceError::Protocol("the browser has closed".to_owned())
}

fn opened(inbox: &Mutex<Inbox>) -> MutexGuard<'_, Inbox> {
    inbox.lock().unwrap_or_else(PoisonError::into_inner)
}

fn listen(mut answers: impl Read, heard: &Sender<Answer>, inbox: &Mutex<Inbox>) {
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
                route(&value, heard, inbox);
            }
        }
        searched = unread.len();
    }
    opened(inbox).closed = true;
}

fn route(message: &Value, heard: &Sender<Answer>, inbox: &Mutex<Inbox>) {
    if let Some(id) = message["id"].as_u64() {
        let result = match message.get("error") {
            Some(error) => Err(error["message"]
                .as_str()
                .unwrap_or("unknown error")
                .to_owned()),
            None => Ok(message["result"].clone()),
        };
        let _ = heard.send(Answer { id, result });
    } else if let Some(method) = message["method"].as_str() {
        opened(inbox).take_in(method, &message["params"]);
    }
}
