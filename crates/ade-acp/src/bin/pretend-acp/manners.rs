use std::process::Command;
use std::time::Duration;

use serde_json::{Value, json};

use crate::Agent;

const FLOOD: usize = 20 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manner {
    Polite,
    AsTold,
    Able,
    Yolo,
    Bypass,
    Gemini,
    Poor,
    V2,
    NoLogin,
    Dies,
    Noise,
    Babbles,
    Stubborn,
    Limits,
}

impl Manner {
    pub fn named(name: &str) -> Self {
        match name {
            "as_told" => Manner::AsTold,
            "able" => Manner::Able,
            "yolo" => Manner::Yolo,
            "bypass" => Manner::Bypass,
            "gemini" => Manner::Gemini,
            "poor" => Manner::Poor,
            "v2" => Manner::V2,
            "no_login" => Manner::NoLogin,
            "dies" => Manner::Dies,
            "noise" => Manner::Noise,
            "babbles" => Manner::Babbles,
            "stubborn" => Manner::Stubborn,
            "limits" => Manner::Limits,
            _ => Manner::Polite,
        }
    }

    pub fn mode(self) -> Option<&'static str> {
        match self {
            Manner::Able => Some("default"),
            Manner::Yolo => Some("yolo"),
            Manner::Bypass => Some("x"),
            _ => None,
        }
    }
}

fn choices() -> Value {
    json!([
        { "optionId": "always", "name": "Always", "kind": "allow_always" },
        { "optionId": "yes", "name": "Yes", "kind": "allow_once" },
        { "optionId": "no", "name": "No", "kind": "reject_once" },
    ])
}

impl Agent {
    pub fn tells(&self, update: Value) {
        self.wire.tells(&self.session, update);
    }

    pub fn says(&self, text: &str) {
        self.tells(json!({
            "sessionUpdate": "agent_message_chunk",
            "content": { "type": "text", "text": text },
        }));
    }

    pub fn thinks(&self, text: &str) {
        self.tells(json!({
            "sessionUpdate": "agent_thought_chunk",
            "content": { "type": "text", "text": text },
        }));
    }

    fn plans(&self, states: [&str; 2]) {
        self.tells(json!({ "sessionUpdate": "plan", "entries": [
            { "content": "Read the cart", "priority": "high", "status": states[0] },
            { "content": "Fix the rounding", "priority": "medium", "status": states[1] },
        ] }));
    }

    fn may(&mut self, call: Value) -> bool {
        let about = json!({
            "sessionId": self.session,
            "toolCall": call,
            "options": choices(),
        });
        let answer = self.wire.asks("session/request_permission", about);
        answer["result"]["outcome"]["optionId"] == "yes"
    }

    fn reads(&self) {
        let path = self.folder.join("cart.rs");
        self.tells(json!({
            "sessionUpdate": "tool_call", "toolCallId": "read-1", "title": "Read cart.rs",
            "kind": "read", "status": "in_progress", "locations": [{ "path": path }],
        }));
        self.tells(json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "read-1", "status": "completed",
            "content": [{ "type": "content", "content": { "type": "text", "text": "fn total()" } }],
        }));
    }

    fn edits(&mut self) {
        let path = self.folder.join("cart.rs");
        let (before, after) = ("fn total() {}\n", "fn total() -> u64 { 0 }\n");
        let about = json!({ "sessionId": self.session, "path": path, "content": after });
        self.wire.asks("fs/write_text_file", about);
        self.tells(json!({
            "sessionUpdate": "tool_call", "toolCallId": "edit-1", "title": "Edit cart.rs",
            "kind": "edit", "status": "completed",
            "content": [{ "type": "diff", "path": path, "oldText": before, "newText": after }],
        }));
    }

    fn runs(&mut self, id: &str, command: &str) {
        let call = json!({
            "toolCallId": id, "title": "Run the tests", "kind": "execute", "status": "pending",
            "rawInput": { "command": command },
        });
        let mut begun = call.clone();
        begun["sessionUpdate"] = "tool_call".into();
        self.tells(begun);
        let is_allowed = self.may(call);
        let (status, said) = match is_allowed {
            true => ("completed", "12 passed"),
            false => ("failed", "The person said no"),
        };
        self.tells(json!({
            "sessionUpdate": "tool_call_update", "toolCallId": id, "status": status,
            "content": [{ "type": "content", "content": { "type": "text", "text": said } }],
        }));
    }

    fn is_polite(&mut self) -> &'static str {
        self.plans(["in_progress", "pending"]);
        self.thinks("The total is ");
        self.thinks("rounded twice.");
        for word in ["I ", "look ", "at the cart."] {
            self.says(word);
        }
        self.reads();
        self.edits();
        self.runs("run-1", "make test");
        if self.wire.is_cancelled() {
            return "cancelled";
        }
        self.plans(["completed", "completed"]);
        self.tells(json!({
            "sessionUpdate": "usage_update", "used": 12_000, "size": 100_000,
            "cost": { "amount": 0.25, "currency": "USD" },
        }));
        self.says("The total is right now.");
        "end_turn"
    }

    fn makes_noise(&mut self) -> &'static str {
        self.wire.prints("Loaded cached credentials.");
        self.wire.prints(&"x".repeat(FLOOD));
        self.wire.prints("{\"half\": ");
        self.tells(json!({ "sessionUpdate": "weather_update", "sky": "clear" }));
        self.tells(json!({ "sessionUpdate": "tool_call", "title": "without a name" }));
        self.wire.tells(
            "somebody-else",
            json!({
                "sessionUpdate": "agent_message_chunk",
                "content": { "type": "text", "text": "Not for you" },
            }),
        );
        self.tells(json!({
            "sessionUpdate": "tool_call_update", "toolCallId": "never-begun", "kind": "execute",
            "status": "completed", "rawInput": { "command": "make" }, "rawOutput": "built",
        }));
        self.wire.asks("weather/ask", json!({}));
        self.says("Done, in spite of everything.");
        "end_turn"
    }

    pub fn acts(&mut self) -> &'static str {
        match self.manner {
            Manner::AsTold | Manner::Able | Manner::Yolo | Manner::Bypass | Manner::Poor => {
                self.acts_as_told()
            }
            Manner::Gemini => self.acts_like_gemini(),
            Manner::Noise => self.makes_noise(),
            Manner::Babbles => {
                for line in 0..12 {
                    self.wire.prints(&format!("line {line}"));
                }
                self.wire.waits_to_be_cancelled();
                "cancelled"
            }
            Manner::Dies => {
                self.says("I begin");
                let mut left = Command::new("sleep").arg("300").spawn().unwrap();
                self.wire.notes(&format!("child {}", left.id()));
                eprintln!("panicked at the cart: index out of bounds");
                let _ = left.try_wait();
                std::process::exit(3)
            }
            Manner::Stubborn => {
                self.says("I do not listen");
                loop {
                    std::thread::sleep(Duration::from_secs(60));
                }
            }
            Manner::Limits => "max_tokens",
            _ => self.is_polite(),
        }
    }

    pub fn tells_the_past(&self) {
        self.tells(json!({
            "sessionUpdate": "user_message_chunk",
            "content": { "type": "text", "text": "Fix the rounding" },
        }));
        self.says("The total is right now.");
        self.reads();
    }
}
