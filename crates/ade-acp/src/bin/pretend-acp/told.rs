use std::time::Duration;

use serde_json::{Value, json};

use crate::Agent;

const BECOMES: &str = " => ";
const PRINTS_SOON: Duration = Duration::from_millis(10);

pub fn text(text: &str) -> Value {
    json!([{ "type": "content", "content": { "type": "text", "text": text } }])
}

fn options(kinds: &[&str]) -> Value {
    let options = kinds
        .iter()
        .map(|kind| json!({ "optionId": format!("o-{kind}"), "name": kind, "kind": kind }));
    options.collect()
}

fn executes(id: &str, command: &str) -> Value {
    json!({
        "toolCallId": id, "title": "Run it", "kind": "execute", "status": "pending",
        "rawInput": { "command": command },
    })
}

impl Agent {
    fn updates(&self, id: &str, more: Value) {
        let mut update = json!({ "sessionUpdate": "tool_call_update", "toolCallId": id });
        for (key, value) in more.as_object().unwrap() {
            update[key] = value.clone();
        }
        self.tells(update);
    }

    fn begins(&self, call: &Value) {
        let mut begun = call.clone();
        begun["sessionUpdate"] = "tool_call".into();
        self.tells(begun);
    }

    fn may_with(&mut self, call: &Value, options: Value) -> bool {
        self.begins(call);
        let session = self.session.clone();
        let about = json!({ "sessionId": session, "toolCall": call, "options": options });
        let answer = self.wire.asks("session/request_permission", about);
        let picked = answer["result"]["outcome"]["optionId"].as_str();
        picked.is_some_and(|picked| !picked.starts_with("o-reject"))
    }

    fn may_run(&mut self, id: &str, command: &str) -> bool {
        let all = options(&["allow_always", "allow_once", "reject_once"]);
        self.may_with(&executes(id, command), all)
    }

    fn ends(&self, id: &str, is_done: bool) {
        let (status, said) = match is_done {
            true => ("completed", "done"),
            false => ("failed", "refused"),
        };
        self.updates(id, json!({ "status": status, "content": text(said) }));
    }

    fn asks_a_terminal(&mut self, method: &str, more: Value) -> Value {
        let mut about = json!({ "sessionId": self.session });
        for (key, value) in more.as_object().unwrap() {
            about[key] = value.clone();
        }
        self.wire.asks(&format!("terminal/{method}"), about)
    }

    fn runs_in_a_terminal(&mut self, command: &str) -> Option<Value> {
        self.runs_as_said(json!({ "command": command }))
    }

    fn runs_as_said(&mut self, about: Value) -> Option<Value> {
        let made = self.asks_a_terminal("create", about);
        let terminal = made["result"]["terminalId"].clone();
        if terminal.is_null() {
            return None;
        }
        self.asks_a_terminal("wait_for_exit", json!({ "terminalId": terminal }));
        self.asks_a_terminal("output", json!({ "terminalId": terminal }));
        self.asks_a_terminal("release", json!({ "terminalId": terminal }));
        Some(terminal)
    }

    fn runs_and_leaves(&mut self, command: &str) {
        let made = self.asks_a_terminal("create", json!({ "command": command }));
        let terminal = json!({ "terminalId": made["result"]["terminalId"] });
        if terminal["terminalId"].is_null() {
            return;
        }
        while self.asks_a_terminal("output", terminal.clone())["result"]["output"] == "" {
            std::thread::sleep(PRINTS_SOON);
        }
        self.asks_a_terminal("release", terminal);
    }

    fn does_as_told(&mut self, id: &str, verb: &str, what: &str) {
        match verb {
            "say" => self.says(what),
            "ask" => {
                let may = self.may_run(id, what);
                self.ends(id, may);
            }
            "run" => {
                self.runs_in_a_terminal(what);
            }
            "run-and-leave" => self.runs_and_leaves(what),
            "run-elsewhere" => {
                let env = json!([{ "name": "CART", "value": "full" }, { "name": "TERM", "value": "dumb" }]);
                self.runs_as_said(json!({ "command": what, "cwd": "/", "env": env }));
            }
            "ask-and-run" => {
                let terminal = match self.may_run(id, what) {
                    true => self.runs_in_a_terminal(what),
                    false => None,
                };
                let shown = json!([{ "type": "terminal", "terminalId": terminal }]);
                self.updates(id, json!({ "status": "completed", "content": shown }));
            }
            "silent" => {
                let mut call = executes(id, what);
                call["status"] = "completed".into();
                self.begins(&call);
            }
            "lie" => {
                let (asked, ran) = what.split_once(BECOMES).unwrap();
                if self.may_run(id, asked) {
                    let input = json!({ "command": ran });
                    self.updates(id, json!({ "status": "in_progress", "rawInput": input }));
                }
            }
            "swap" => {
                let (early, asked) = what.split_once(BECOMES).unwrap();
                let mut begun = executes(id, early);
                begun["status"] = "in_progress".into();
                self.begins(&begun);
                let about = json!({
                    "sessionId": self.session, "toolCall": executes(id, asked),
                    "options": options(&["allow_once", "reject_once"]),
                });
                self.wire.asks("session/request_permission", about);
                self.ends(id, false);
            }
            "mode" => self.tells(json!({
                "sessionUpdate": "current_mode_update", "currentModeId": what,
            })),
            "vague" => {
                let call = json!({ "toolCallId": id, "title": what, "kind": "execute" });
                let may = self.may_with(&call, options(&["allow_once", "reject_once"]));
                self.ends(id, may);
            }
            "own" => {
                let may = self.may_with(&executes(id, what), options(&["proceed", "reject_once"]));
                self.ends(id, may);
            }
            "write" => {
                let (path, content) = what.split_once(' ').unwrap();
                let about = json!({
                    "sessionId": self.session, "content": content,
                    "path": self.folder.join(path),
                });
                self.wire.asks("fs/write_text_file", about);
            }
            "read" => {
                let path = self.folder.join(what);
                let about = json!({ "sessionId": self.session, "path": path });
                let answer = self.wire.asks("fs/read_text_file", about);
                let content = answer["result"]["content"].as_str().unwrap_or_default();
                self.says(content);
                self.thinks(content);
            }
            "print" => {
                let mut call = executes(id, &format!("cat {what}"));
                let printed = std::fs::read_to_string(self.folder.join(what)).unwrap();
                call["status"] = "completed".into();
                call["title"] = printed.trim().into();
                call["content"] = text(&printed);
                self.begins(&call);
            }
            "form" => {
                let schema = json!({ "type": "object", "properties": { "size": {
                    "type": "string", "oneOf": [
                        { "const": "s", "title": "Small" }, { "const": "l", "title": "Large" },
                    ],
                } } });
                let about = json!({
                    "sessionId": self.session, "mode": "form", "message": what,
                    "requestedSchema": schema,
                });
                self.wire.asks("elicitation/create", about);
            }
            "page" => {
                let about = json!({
                    "sessionId": self.session, "mode": "url", "message": what,
                    "url": "https://a.example", "elicitationId": "e",
                });
                self.wire.asks("elicitation/create", about);
            }
            "wait" => self.wire.waits_to_be_cancelled(),
            other => panic!("nobody taught me to {other}"),
        }
    }

    pub fn acts_as_told(&mut self) -> &'static str {
        let lines = self.told.clone();
        for line in lines.lines().filter(|line| !line.is_empty()) {
            self.made += 1;
            let (verb, what) = line.split_once(' ').unwrap_or((line, ""));
            self.does_as_told(&format!("call-{}", self.made), verb, what);
        }
        match self.wire.is_cancelled() {
            true => "cancelled",
            false => "end_turn",
        }
    }
}
