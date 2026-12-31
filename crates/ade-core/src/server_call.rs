use serde_json::Value;

use crate::deeds;
use crate::trace::{ToolStatus, TraceEvent, TraceKind, TracePayload};

const LEFT_OUT: [char; 2] = ['…', '↵'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallState {
    Running,
    Waits,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ServerCall<'a> {
    pub server: &'a str,
    pub tool: &'a str,
    pub input: &'a Value,
    pub output: Option<&'a str>,
    named: &'a str,
    status: ToolStatus,
    is_running: bool,
}

impl<'a> ServerCall<'a> {
    pub fn of(event: &'a TraceEvent) -> Option<Self> {
        if event.kind != TraceKind::ToolCall {
            return None;
        }
        let TracePayload::Tool {
            tool: named,
            input,
            output,
            status,
        } = &event.payload
        else {
            return None;
        };
        let (server, tool) = deeds::server_and_tool(named)?;
        Some(Self {
            server,
            tool,
            input,
            output: output.as_deref(),
            named,
            status: *status,
            is_running: event.is_running(),
        })
    }

    pub fn is_ours(&self) -> bool {
        deeds::is_our_server(self.server)
    }

    pub fn name(&self) -> String {
        format!("{}: {}", self.server, self.tool)
    }

    pub fn failed(&self) -> bool {
        self.status == ToolStatus::Failed
    }

    pub fn state(&self, waits: bool) -> CallState {
        match (self.failed(), self.is_running) {
            (true, _) => CallState::Failed,
            (false, false) => CallState::Done,
            (false, true) if waits => CallState::Waits,
            (false, true) => CallState::Running,
        }
    }

    pub fn is_asked_about_in(&self, permission: &TraceEvent) -> bool {
        let TracePayload::Permission { tool, detail, .. } = &permission.payload else {
            return false;
        };
        permission.awaits_user() && *tool == deeds::label(self.named) && self.speaks_of(detail)
    }

    fn speaks_of(&self, detail: &str) -> bool {
        let (asked, is_cut) = (pressed(detail), detail.ends_with(LEFT_OUT));
        let says_it = |text: &str| {
            let text = pressed(text);
            text == asked || (is_cut && text.starts_with(&asked))
        };
        asked.is_empty()
            || says_it(&self.input.to_string())
            || self.input.as_object().is_some_and(|fields| {
                let mut said = fields.values().filter_map(Value::as_str);
                said.any(says_it)
            })
    }
}

fn pressed(text: &str) -> String {
    text.chars()
        .filter(|letter| !letter.is_whitespace() && !LEFT_OUT.contains(letter))
        .collect()
}
