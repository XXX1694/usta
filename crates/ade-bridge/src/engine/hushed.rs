use std::path::{Path, PathBuf};

use ade_core::{EventBus, is_private};
use serde_json::Value;

use super::room::Errand;
use crate::event::HookKind;
use crate::server::Incoming;

const APART: [char; 14] = [
    '"', '\'', '`', '(', ')', '<', '>', ';', '|', '&', '=', ',', '{', '}',
];

pub(super) enum Learns {
    Nothing,
    First,
    Meanwhile,
}

pub(super) async fn learns(bus: &EventBus, folder: PathBuf) {
    let root = folder.clone();
    let read = tokio::task::spawn_blocking(move || ade_git::secrets_of(&root));
    if let Ok(values) = read.await {
        bus.hides(&folder, values);
    }
}

pub(super) fn learns_beside(bus: &EventBus, folder: &Path) {
    let (bus, folder) = (bus.clone(), folder.to_owned());
    tokio::spawn(async move { learns(&bus, folder).await });
}

impl Errand {
    pub(super) fn learns(&self) -> Learns {
        let Errand::Hook(message) = self else {
            return Learns::Nothing;
        };
        let (Incoming::Event { event, .. } | Incoming::Ask { event, .. }) = &**message else {
            return Learns::Nothing;
        };
        match &event.kind {
            HookKind::UserPromptSubmit { .. } => Learns::Meanwhile,
            HookKind::PreToolUse(call) if names_a_private_file(&call.tool_input) => Learns::First,
            HookKind::PostToolUse { tool_input, .. }
            | HookKind::PostToolUseFailure { tool_input, .. }
                if names_a_private_file(tool_input) =>
            {
                Learns::First
            }
            _ => Learns::Nothing,
        }
    }
}

fn names_a_private_file(input: &Value) -> bool {
    match input {
        Value::String(text) => text
            .split(|letter: char| letter.is_whitespace() || APART.contains(&letter))
            .any(|word| !word.is_empty() && is_private(word)),
        Value::Array(all) => all.iter().any(names_a_private_file),
        Value::Object(all) => all.values().any(names_a_private_file),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_private_file_is_seen_in_what_a_tool_is_asked() {
        for input in [
            json!({ "command": "cat .env" }),
            json!({ "command": "KEY=$(cut -d= -f2 web/.env.local) npm start" }),
            json!({ "file_path": "/work/shop/.env" }),
            json!({ "command": "openssl rsa -in \"certs/server.key\"" }),
        ] {
            assert!(names_a_private_file(&input), "{input}");
        }
        for input in [
            json!({ "command": "cargo test --workspace" }),
            json!({ "file_path": "src/env.rs", "content": "let a = 1;" }),
            json!({ "command": "cat .env.example" }),
        ] {
            assert!(!names_a_private_file(&input), "{input}");
        }
    }
}
