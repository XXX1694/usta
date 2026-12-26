use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::{BufRead as _, Write as _, stdin, stdout};
use std::path::PathBuf;

use serde_json::{Value, json};

#[derive(Debug)]
pub enum Said {
    Asks {
        id: Value,
        method: String,
        about: Value,
    },
    Tells {
        method: String,
    },
    Answers {
        id: Value,
        answer: Value,
    },
}

pub struct Wire {
    asked: u64,
    waiting: VecDeque<Said>,
    notes: Option<PathBuf>,
    is_cancelled: bool,
}

fn read(line: &str) -> Said {
    let mut said: Value = serde_json::from_str(line).unwrap();
    let id = said["id"].take();
    let about = said["params"].take();
    match (said["method"].as_str(), id.is_null()) {
        (Some(method), false) => Said::Asks {
            id,
            method: method.to_owned(),
            about,
        },
        (Some(method), true) => Said::Tells {
            method: method.to_owned(),
        },
        (None, _) => Said::Answers { id, answer: said },
    }
}

impl Wire {
    pub fn over(notes: Option<PathBuf>) -> Self {
        Self {
            asked: 0,
            waiting: VecDeque::new(),
            notes,
            is_cancelled: false,
        }
    }

    fn reads(&mut self) -> Option<Said> {
        let mut line = String::new();
        let count = stdin().lock().read_line(&mut line).unwrap_or_default();
        if count == 0 {
            return None;
        }
        self.notes(line.trim_end());
        let said = read(&line);
        let cancels = matches!(&said, Said::Tells { method } if method == "session/cancel");
        self.is_cancelled |= cancels;
        Some(said)
    }

    pub fn hears(&mut self) -> Option<Said> {
        self.waiting.pop_front().or_else(|| self.reads())
    }

    pub fn is_cancelled(&mut self) -> bool {
        std::mem::take(&mut self.is_cancelled)
    }

    pub fn waits_to_be_cancelled(&mut self) {
        while !self.is_cancelled {
            match self.reads() {
                Some(said) => self.waiting.push_back(said),
                None => std::process::exit(0),
            }
        }
    }

    pub fn notes(&self, line: &str) {
        if let Some(notes) = &self.notes {
            let file = OpenOptions::new().create(true).append(true).open(notes);
            writeln!(file.unwrap(), "{line}").unwrap();
        }
    }

    pub fn prints(&self, line: &str) {
        let mut out = stdout().lock();
        let written = writeln!(out, "{line}").and_then(|()| out.flush());
        if written.is_err() {
            std::process::exit(0);
        }
    }

    pub fn answers(&self, id: &Value, result: Value) {
        self.prints(&json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string());
    }

    pub fn refuses(&self, id: &Value, error: Value) {
        self.prints(&json!({ "jsonrpc": "2.0", "id": id, "error": error }).to_string());
    }

    pub fn tells(&self, session: &str, update: Value) {
        let about = json!({ "sessionId": session, "update": update });
        let line = json!({ "jsonrpc": "2.0", "method": "session/update", "params": about });
        self.prints(&line.to_string());
    }

    pub fn asks(&mut self, method: &str, about: Value) -> Value {
        self.asked += 1;
        let number = json!(format!("p{}", self.asked));
        self.prints(
            &json!({ "jsonrpc": "2.0", "id": number, "method": method, "params": about })
                .to_string(),
        );
        loop {
            match self.reads() {
                Some(Said::Answers { id, answer }) if id == number => return answer,
                Some(other) => self.waiting.push_back(other),
                None => std::process::exit(0),
            }
        }
    }
}
