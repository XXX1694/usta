use ade_core::{
    AgentStatus, EventBus, PermissionDecision, SessionTask, TaskState, TraceKind, TracePayload,
};
use serde_json::Value;

use super::Live;
use crate::describe::{first_line, said_line, shorten};
use crate::event::{HookEvent, HookKind};
use crate::paste::without_paste_marks;
use crate::status::StatusLine;

const TITLE: usize = 72;
const SUMMARY: usize = 120;

impl Live {
    pub(super) fn handle(&mut self, event: HookEvent, bus: &EventBus) {
        if let Some(surprise) = self.absorb(&event.common) {
            bus.publish_trace(self.trace(TraceKind::Error, surprise).finished());
        }
        let inside_subagent = event.common.agent_id.is_some();
        match event.kind {
            HookKind::SessionStart { source } => {
                if source == "clear" {
                    self.session.cleared_at = Some(ade_core::time::now());
                }
                if !self.session.agent_status.is_ended()
                    && self.session.agent_status != AgentStatus::Working
                {
                    self.session.activity = Some(match source.as_str() {
                        "resume" => "Picked up where it stopped".to_owned(),
                        "clear" => "Started over with a clean conversation".to_owned(),
                        _ => "Waiting for your first message".to_owned(),
                    });
                }
            }
            HookKind::UserPromptSubmit { prompt } => self.prompt(&prompt, bus),
            HookKind::PreToolUse(call) => self.tool_started(&call, bus),
            HookKind::PostToolUse {
                tool_name,
                tool_input,
                tool_use_id,
                tool_response,
                ..
            } => self.tool_finished(
                &tool_name,
                &tool_input,
                tool_use_id.as_deref(),
                &tool_response,
                bus,
            ),
            HookKind::PostToolUseFailure {
                tool_name,
                tool_input,
                tool_use_id,
                error,
                ..
            } => self.tool_failed(&tool_name, &tool_input, tool_use_id.as_deref(), &error, bus),
            HookKind::PermissionDenied(call) => self.denied_by_claude(&call, bus),
            HookKind::Notification {
                message,
                notification_type,
            } => {
                if matches!(
                    notification_type.as_str(),
                    "agent_needs_input" | "elicitation_dialog" | "elicitation_url_dialog"
                ) {
                    self.needs_you(shorten(&message, SUMMARY));
                }
            }
            HookKind::MessageDisplay {
                message_id,
                index,
                last,
                delta,
                ..
            } => {
                if !inside_subagent {
                    self.display(&message_id, index, last, delta, bus);
                }
            }
            HookKind::Stop {
                last_assistant_message,
                ..
            } => self.stopped(last_assistant_message.as_deref(), bus),
            HookKind::StopFailure {
                error,
                error_details,
            } => self.stop_failed(&error, &error_details, bus),
            HookKind::SubagentStart => {
                if let Some(kind) = event.common.agent_type.filter(|kind| !kind.is_empty()) {
                    self.working(format!("Subagent {kind} is working"));
                }
            }
            HookKind::TaskCreated {
                task_id,
                task_subject,
                ..
            } => self.task(&task_id, &task_subject, TaskState::Pending),
            HookKind::TaskCompleted {
                task_id,
                task_subject,
            } => self.task(&task_id, &task_subject, TaskState::Done),
            HookKind::PreCompact => self.working("Compacting the conversation"),
            HookKind::PostCompact => self.working("Continuing after compacting"),
            HookKind::Interrupt => {
                self.cancel_asks(PermissionDecision::Cancelled, bus);
                self.drop_checks(bus);
                self.close_message(bus);
                self.rest("Interrupted");
            }
            HookKind::SessionEnd { .. } => {
                self.cancel_asks(PermissionDecision::Cancelled, bus);
                self.drop_checks(bus);
                self.close_message(bus);
            }
            HookKind::SubagentStop { .. }
            | HookKind::CwdChanged
            | HookKind::PostToolBatch
            | HookKind::PermissionRequest { .. }
            | HookKind::Other => {}
        }
    }

    pub(super) fn rest(&mut self, activity: impl Into<String>) {
        if !self.session.agent_status.is_ended() {
            self.session.agent_status = if self.session.diff.files > 0 {
                AgentStatus::ReadyForReview
            } else {
                AgentStatus::Idle
            };
        }
        self.session.activity = Some(activity.into());
        self.session.attention = None;
    }

    fn prompt(&mut self, prompt: &str, bus: &EventBus) {
        self.cancel_asks(PermissionDecision::Cancelled, bus);
        self.drop_checks(bus);
        self.gate_tries = 0;
        self.close_message(bus);
        let prompt = without_paste_marks(prompt);
        let event = self
            .trace(TraceKind::Prompt, first_line(&prompt, SUMMARY))
            .with_payload(TracePayload::Text {
                text: prompt.clone(),
            });
        bus.publish_trace(event.finished());
        if self.session.prompt.is_empty() {
            self.session.title = first_line(&prompt, TITLE);
            self.session.prompt = prompt;
        }
        self.wake();
        self.working("Thinking");
    }

    fn stopped(&mut self, last: Option<&str>, bus: &EventBus) {
        self.cancel_asks(PermissionDecision::Cancelled, bus);
        self.conclude(last, bus);
        let said = last.map(|last| said_line(last, SUMMARY));
        self.rest(
            said.filter(|said| !said.is_empty())
                .unwrap_or_else(|| "Finished".to_owned()),
        );
    }

    fn stop_failed(&mut self, error: &Value, details: &Value, bus: &EventBus) {
        let reason = [error, details]
            .into_iter()
            .find_map(|value| match value {
                Value::String(text) if !text.is_empty() => Some(text.clone()),
                Value::Null | Value::String(_) => None,
                other => Some(other.to_string()),
            })
            .unwrap_or_else(|| "Claude Code did not say why".to_owned());
        self.close_message(bus);
        let event = self
            .trace(TraceKind::Error, "The turn stopped on an error")
            .with_payload(TracePayload::Text {
                text: reason.clone(),
            });
        bus.publish_trace(event.finished());
        self.needs_you(format!("The turn stopped: {}", shorten(&reason, SUMMARY)));
    }

    pub(super) fn task(&mut self, id: &Value, subject: &str, state: TaskState) {
        let key = match id {
            Value::String(text) => text.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        };
        let title = if subject.is_empty() {
            self.task_ids.get(&key).cloned().unwrap_or_default()
        } else {
            subject.to_owned()
        };
        if title.is_empty() {
            return;
        }
        if !key.is_empty() {
            self.task_ids.insert(key, title.clone());
        }
        match self
            .session
            .tasks
            .iter_mut()
            .find(|task| task.title == title)
        {
            Some(task) => task.state = state,
            None => {
                let mut task = SessionTask::new(title);
                task.state = state;
                self.session.tasks.push(task);
            }
        }
    }

    pub(super) fn todos(&mut self, input: &Value) {
        let Some(todos) = input.get("todos").and_then(Value::as_array) else {
            return;
        };
        self.session.tasks = todos
            .iter()
            .filter_map(|todo| {
                let title = todo.get("content").and_then(Value::as_str)?;
                let mut task = SessionTask::new(title);
                task.state = match todo.get("status").and_then(Value::as_str) {
                    Some("completed") => TaskState::Done,
                    Some("in_progress") => TaskState::InProgress,
                    _ => TaskState::Pending,
                };
                Some(task)
            })
            .collect();
    }

    pub(super) fn status(&mut self, status: &StatusLine) {
        if let Some(context) = status.context() {
            self.session.context = Some(context);
        }
        if let Some(plan) = status.plan() {
            self.session.plan = Some(plan);
        }
        if let Some(model) = status.model_name() {
            self.session.model = Some(model.to_owned());
        }
        self.session.effort = status.effort.or(self.session.effort);
        if let Some(name) = status
            .session_name
            .as_deref()
            .filter(|name| !name.is_empty())
        {
            self.session.title = shorten(name, TITLE);
        }
    }
}
