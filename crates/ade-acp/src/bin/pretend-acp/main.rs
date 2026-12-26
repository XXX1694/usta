#![allow(clippy::unwrap_used, clippy::expect_used)]

mod gemini;
mod manners;
mod told;
mod wire;

use std::path::PathBuf;

use serde_json::{Value, json};

use manners::Manner;
use wire::{Said, Wire};

const NO_LOGIN: i64 = -32_000;

struct Agent {
    wire: Wire,
    manner: Manner,
    session: String,
    folder: PathBuf,
    told: String,
    made: u64,
}

fn told(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

fn modes(now: &str) -> Value {
    json!({
        "currentModeId": now,
        "availableModes": [
            { "id": "default", "name": "Default" },
            { "id": "plan", "name": "Plan" },
            { "id": "yolo", "name": "YOLO" },
            { "id": "x", "name": "Bypass Permissions" },
        ],
    })
}

impl Agent {
    fn greets(&self) -> Value {
        let version = if self.manner == Manner::V2 { 2 } else { 1 };
        let able = match self.manner {
            Manner::Poor => json!({}),
            _ => json!({
                "loadSession": true,
                "promptCapabilities": { "image": true, "embeddedContext": true },
            }),
        };
        json!({
            "protocolVersion": version,
            "agentCapabilities": able,
            "agentInfo": { "name": "pretend", "title": "Pretend", "version": "1.0" },
        })
    }

    fn lives(&mut self) {
        while let Some(said) = self.wire.hears() {
            match said {
                Said::Asks { id, method, about } => self.is_asked(&id, &method, &about),
                Said::Tells { .. } | Said::Answers { .. } => {}
            }
        }
    }

    fn is_asked(&mut self, id: &Value, method: &str, about: &Value) {
        match method {
            "initialize" => self.wire.answers(id, self.greets()),
            "session/new" => {
                if self.manner == Manner::NoLogin {
                    let error = json!({ "code": NO_LOGIN, "message": "Authentication required" });
                    return self.wire.refuses(id, error);
                }
                self.folder = told(about, "cwd").into();
                let mut opened = json!({ "sessionId": self.session });
                if let Some(mode) = self.manner.mode() {
                    opened["modes"] = modes(mode);
                }
                self.wire.answers(id, opened);
                if self.manner.mode().is_some() {
                    self.tells(json!({
                        "sessionUpdate": "available_commands_update",
                        "availableCommands": [{ "name": "init", "description": "Write the rules" }],
                    }));
                }
            }
            "session/set_mode" => {
                self.wire.answers(id, Value::Null);
                self.tells(json!({
                    "sessionUpdate": "current_mode_update", "currentModeId": about["modeId"],
                }));
            }
            "session/load" => {
                self.folder = told(about, "cwd").into();
                self.session = told(about, "sessionId");
                self.tells_the_past();
                self.wire.answers(id, Value::Null);
            }
            "session/prompt" => {
                let blocks = about["prompt"].as_array().unwrap();
                self.told = told(blocks.last().unwrap(), "text");
                let reason = self.acts();
                self.wire.answers(id, json!({ "stopReason": reason }));
            }
            _ => self
                .wire
                .refuses(id, json!({ "code": -32601, "message": method })),
        }
    }
}

fn main() {
    let mut words = std::env::args().skip(1);
    let manner = Manner::named(&words.next().unwrap_or_default());
    let notes = words.next().map(PathBuf::from);
    let mut agent = Agent {
        wire: Wire::over(notes),
        manner,
        session: "pretend-1".to_owned(),
        folder: PathBuf::new(),
        told: String::new(),
        made: 0,
    };
    agent.lives();
}
