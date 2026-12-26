use std::path::Path;

use serde_json::{Value, json};

use crate::Agent;
use crate::told::text;

const YES: &str = "proceed_once";
const SHELL: &str = "run_shell_command";
const EDIT: &str = "replace";

fn beside(wish: &Value, folder: &Path) -> String {
    let place = match wish["in"].as_str() {
        Some(folder) => format!("[in {folder}]"),
        None => format!("[current working directory {}]", folder.display()),
    };
    let why = wish["why"].as_str();
    let why = why.map(|why| format!(" ({})", why.replace('\n', " ")));
    let aside = if wish["aside"] == true {
        " [background]"
    } else {
        ""
    };
    format!("{place}{}{aside}", why.unwrap_or_default())
}

impl Agent {
    fn shows(&self, kind: &str, call: &Value, status: &str, content: Value) {
        let mut shown = call.clone();
        shown["sessionUpdate"] = kind.into();
        shown["status"] = status.into();
        shown["content"] = content;
        self.tells(shown);
    }

    fn may_do(&mut self, call: &Value, content: &Value) -> bool {
        self.shows("tool_call", call, "pending", content.clone());
        let mut asked = call.clone();
        asked["status"] = "pending".into();
        asked["content"] = content.clone();
        let about = json!({
            "sessionId": self.session,
            "options": [
                { "optionId": YES, "name": "Allow", "kind": "allow_once" },
                { "optionId": "cancel", "name": "Reject", "kind": "reject_once" },
            ],
            "toolCall": asked,
        });
        let answer = self.wire.asks("session/request_permission", about);
        let is_allowed = answer["result"]["outcome"]["optionId"] == YES;
        if !is_allowed {
            let name = call["toolCallId"].as_str().unwrap_or_default();
            let name = name.split('-').next().unwrap_or_default();
            let said = format!("Tool \"{name}\" was canceled by the user.");
            self.tells(json!({
                "sessionUpdate": "tool_call_update", "toolCallId": call["toolCallId"],
                "status": "failed", "content": text(&said), "kind": call["kind"],
            }));
        }
        is_allowed
    }

    fn runs_by_its_shell(&mut self, wish: &Value) {
        let call = json!({
            "toolCallId": format!("{SHELL}-{}", self.made),
            "title": wish["runs"], "locations": [], "kind": "execute",
        });
        let content = text(&beside(wish, &self.folder));
        match wish["silent"] == true {
            true => self.shows("tool_call", &call, "in_progress", content),
            false if self.may_do(&call, &content) => {}
            false => return,
        }
        self.shows("tool_call_update", &call, "completed", text("done"));
    }

    fn edits_a_file(&mut self, wish: &Value) {
        let path = self.folder.join(wish["edits"].as_str().unwrap());
        let before = std::fs::read_to_string(&path).ok();
        let call = json!({
            "toolCallId": format!("{EDIT}-{}", self.made),
            "title": format!("{}: a change", path.display()),
            "locations": [{ "path": path }], "kind": "edit",
        });
        let content = json!([{
            "type": "diff", "path": path, "oldText": before, "newText": wish["becomes"],
            "_meta": { "kind": if before.is_some() { "modify" } else { "add" } },
        }]);
        if !self.may_do(&call, &content) {
            return;
        }
        let writes = match &wish["writes"] {
            Value::Null => &wish["becomes"],
            other => other,
        };
        let about = json!({ "sessionId": self.session, "path": path, "content": writes });
        self.wire.asks("fs/write_text_file", about);
        self.shows("tool_call_update", &call, "completed", content);
    }

    pub fn acts_like_gemini(&mut self) -> &'static str {
        for line in self.told.clone().lines() {
            let wish: Value = serde_json::from_str(line).unwrap();
            self.made += 1;
            match wish["edits"].is_string() {
                true => self.edits_a_file(&wish),
                false => self.runs_by_its_shell(&wish),
            }
            if wish["waits"] == true {
                self.wire.waits_to_be_cancelled();
            }
        }
        match self.wire.is_cancelled() {
            true => "cancelled",
            false => "end_turn",
        }
    }
}
