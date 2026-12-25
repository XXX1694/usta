use std::path::PathBuf;

use ade_core::SessionId;
use axum::body::Bytes;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};

use super::Shared;
use crate::event::{Common, HookEvent, HookKind, ToolCall};

pub(super) const BEFORE_TOOL: &str = "BeforeTool";
const PATHS: [&str; 2] = ["file_path", "path"];

#[derive(Deserialize)]
struct Before {
    #[serde(default)]
    tool_name: String,
    #[serde(default)]
    tool_input: Value,
    #[serde(default)]
    cwd: Option<PathBuf>,
}

fn named<'a>(input: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| input.get(key)?.as_str())
}

impl Before {
    fn what(&self) -> Option<&str> {
        named(&self.tool_input, &["command"]).or_else(|| named(&self.tool_input, &PATHS))
    }

    fn event(&self) -> HookEvent {
        let (tool, input) = match self.tool_name.as_str() {
            "run_shell_command" => ("Bash".to_owned(), self.tool_input.clone()),
            "write_file" => ("Write".to_owned(), self.tool_input.clone()),
            "replace" => ("Edit".to_owned(), self.tool_input.clone()),
            other => (format!("mcp__gemini__{other}"), self.tool_input.clone()),
        };
        let common = Common {
            cwd: self.cwd.clone(),
            ..Common::default()
        };
        let call = ToolCall {
            tool_name: tool,
            tool_input: input,
            ..ToolCall::default()
        };
        HookEvent::said(common, HookKind::PreToolUse(call))
    }
}

pub(super) async fn judged(shared: &Shared, session: SessionId, body: &Bytes) -> Response {
    let Ok(before) = serde_json::from_slice::<Before>(body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let reason = shared.judges(session, &before.event()).await;
    let was_given = before
        .what()
        .is_some_and(|it| shared.was_given(session, it));
    match reason.filter(|_| !was_given) {
        Some(reason) => (
            [(header::CONTENT_TYPE, "application/json")],
            json!({ "decision": "deny", "reason": reason }).to_string(),
        )
            .into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}
