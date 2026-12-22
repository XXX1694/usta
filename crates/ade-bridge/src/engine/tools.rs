use ade_core::{
    EventBus, PermissionDecision, TaskState, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use serde_json::Value;

use super::Live;
use crate::describe::{
    activity, detail, file_name, is_edit, is_silent, is_subagent, output, shorten, summary,
    tool_label,
};
use crate::event::ToolCall;
use crate::patch::file_change;

const OUTPUT_LIMIT: usize = 24 * 1024;
const NOT_ALLOWED: &str = "Not allowed";

fn not_allowed(running: TraceEvent) -> TraceEvent {
    let payload = match running.payload.clone() {
        TracePayload::Command { command, .. } => TracePayload::Command {
            command,
            exit_code: Some(1),
            output: NOT_ALLOWED.to_owned(),
        },
        TracePayload::Tool { tool, input, .. } => TracePayload::Tool {
            tool,
            input,
            output: Some(NOT_ALLOWED.to_owned()),
            status: ToolStatus::Failed,
        },
        other => other,
    };
    running.with_payload(payload).finished()
}

impl Live {
    pub(super) fn tool_started(&mut self, call: &ToolCall, bus: &EventBus) {
        let tool = call.tool_name.as_str();
        self.working(activity(tool, &call.tool_input));
        match tool {
            "TodoWrite" => self.todos(&call.tool_input),
            "TaskUpdate" => self.task_update(&call.tool_input),
            _ => {}
        }
        if is_silent(tool) || is_edit(tool) {
            return;
        }
        self.close_message(bus);
        let event = self.started(tool, &call.tool_input);
        let Some(id) = &call.tool_use_id else {
            bus.publish_trace(event);
            return;
        };
        if self.refused.remove(id) {
            bus.publish_trace(not_allowed(event));
            return;
        }
        bus.publish_trace(event.clone());
        self.tools.insert(id.clone(), event);
    }

    pub(super) fn refused(&mut self, call: &ToolCall, bus: &EventBus) {
        let Some(id) = call
            .tool_use_id
            .as_ref()
            .filter(|_| !is_edit(&call.tool_name))
        else {
            return;
        };
        if let Some(running) = self.tools.remove(id) {
            bus.publish_trace(not_allowed(running));
        } else {
            self.refused.insert(id.clone());
        }
    }

    fn started(&self, tool: &str, input: &Value) -> TraceEvent {
        if tool == "Bash" {
            let command = input
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or_default();
            return self
                .trace(TraceKind::Command, summary(tool, input))
                .with_payload(TracePayload::Command {
                    command: command.to_owned(),
                    exit_code: None,
                    output: String::new(),
                });
        }
        let kind = if is_subagent(tool) {
            TraceKind::Subagent
        } else {
            TraceKind::ToolCall
        };
        self.trace(kind, summary(tool, input))
            .with_payload(TracePayload::Tool {
                tool: tool_label(tool),
                input: input.clone(),
                output: None,
                status: ToolStatus::Running,
            })
    }

    fn task_update(&mut self, input: &Value) {
        let state = match input.get("status").and_then(Value::as_str) {
            Some("completed") => TaskState::Done,
            Some("in_progress") => TaskState::InProgress,
            Some("pending") => TaskState::Pending,
            _ => return,
        };
        let id = input.get("taskId").cloned().unwrap_or(Value::Null);
        self.task(&id, "", state);
    }

    pub(super) fn tool_finished(
        &mut self,
        tool: &str,
        input: &Value,
        id: Option<&str>,
        response: &Value,
        bus: &EventBus,
    ) {
        self.permission_settled(tool, input, PermissionDecision::AllowOnce, bus);
        if tool == "AskUserQuestion" {
            self.questions_answered(response, bus);
            return;
        }
        if is_edit(tool) {
            self.edited(input, response, bus);
            return;
        }
        if is_silent(tool) {
            return;
        }
        let running = id
            .and_then(|id| self.tools.remove(id))
            .unwrap_or_else(|| self.started(tool, input));
        let payload = match running.payload.clone() {
            TracePayload::Command { command, .. } => TracePayload::Command {
                command,
                exit_code: Some(0),
                output: output(response, OUTPUT_LIMIT),
            },
            TracePayload::Tool { tool, input, .. } => TracePayload::Tool {
                tool,
                input,
                output: Some(output(response, OUTPUT_LIMIT)),
                status: ToolStatus::Completed,
            },
            other => other,
        };
        bus.publish_trace(running.with_payload(payload).finished());
    }

    pub(super) fn tool_failed(
        &mut self,
        tool: &str,
        input: &Value,
        id: Option<&str>,
        error: &Value,
        bus: &EventBus,
    ) {
        self.permission_settled(tool, input, PermissionDecision::Deny, bus);
        if is_silent(tool) {
            return;
        }
        let said = output(error, OUTPUT_LIMIT);
        let running = id
            .and_then(|id| self.tools.remove(id))
            .unwrap_or_else(|| self.started(tool, input));
        let payload = match running.payload.clone() {
            TracePayload::Command { command, .. } => TracePayload::Command {
                command,
                exit_code: Some(1),
                output: said,
            },
            TracePayload::Tool { tool, input, .. } => TracePayload::Tool {
                tool,
                input,
                output: Some(said),
                status: ToolStatus::Failed,
            },
            other => other,
        };
        bus.publish_trace(running.with_payload(payload).finished());
    }

    fn edited(&mut self, input: &Value, response: &Value, bus: &EventBus) {
        let change = file_change(input, response);
        if change.path.is_empty() {
            return;
        }
        let verb = if change.created { "Create" } else { "Edit" };
        let event = self
            .trace(
                TraceKind::FileEdit,
                format!(
                    "{verb} {} (+{} −{})",
                    file_name(&change.path),
                    change.added,
                    change.removed
                ),
            )
            .with_payload(TracePayload::FileEdit {
                path: change.path.clone(),
                added: change.added,
                removed: change.removed,
                diff: change.diff,
            });
        self.close_message(bus);
        bus.publish_trace(event.finished());
        if !self.touched.contains(&change.path) {
            self.touched.push(change.path);
        }
        if self.session.branch.is_some() {
            return;
        }
        let diff = &mut self.session.diff;
        diff.added = diff.added.saturating_add(change.added);
        diff.removed = diff.removed.saturating_add(change.removed);
        diff.files = u32::try_from(self.touched.len()).unwrap_or(u32::MAX);
    }

    pub(super) fn denied_by_claude(&mut self, call: &ToolCall, bus: &EventBus) {
        let tool = tool_label(&call.tool_name);
        let what = detail(&call.tool_name, &call.tool_input);
        let event = self
            .trace(
                TraceKind::Permission,
                shorten(&format!("Auto mode did not allow {tool}: {what}"), 160),
            )
            .with_payload(TracePayload::Permission {
                request_id: format!("denied-{}", call.tool_use_id.as_deref().unwrap_or(&tool)),
                tool,
                detail: what,
                asked: None,
                decision: Some(PermissionDecision::Deny),
            });
        bus.publish_trace(event.finished());
        let running = call
            .tool_use_id
            .as_ref()
            .and_then(|id| self.tools.remove(id));
        if let Some(running) = running {
            bus.publish_trace(not_allowed(running));
        }
    }
}
