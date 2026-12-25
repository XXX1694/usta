use std::sync::Arc;

use ade_core::deeds;
use ade_core::{
    AgentSpent, BusEvent, EventBus, PermissionDecision, TaskState, ToolStatus, TraceEvent,
    TraceKind, TracePayload, refused_by_claude,
};
use ade_words::Told;
use serde_json::Value;

use super::Live;
use super::asks::NOT_ALLOWED;
use super::asks::in_brief;
use super::hand_in::used_by;
use super::letters::is_letter;
use super::running::{Outcome, settled};
use crate::agent::Agent;
use crate::asked::QUESTION_TOOL;
use crate::describe::{
    activity, detail, file_name, is_edit, is_silent, is_subagent, note, output, summary, tool_label,
};
use crate::event::ToolCall;
use crate::patch::file_change;
use crate::private::kept;
use crate::report::Used;

const OUTPUT_LIMIT: usize = 24 * 1024;
const LAUNCHED: &str = "async_launched";

impl Live {
    pub(super) fn tool_started(&mut self, by: &Agent, call: &ToolCall, bus: &EventBus) {
        if self.tools.has_ended(call.tool_use_id.as_deref()) {
            return;
        }
        self.moves_on(by, call, bus);
        self.call_begins(by, call);
        let tool = call.tool_name.as_str();
        let named = call.named.as_deref();
        let doing = self.writing(tool, &call.tool_input);
        let doing = doing.unwrap_or_else(|| {
            let folder = &self.session.project_root;
            activity(tool, &call.tool_input, named, folder)
        });
        self.uses_a_tool(by, doing, note(tool, &call.tool_input));
        match tool {
            "TodoWrite" if by.is_main() => self.todos(&call.tool_input),
            "TaskUpdate" if by.is_main() => self.task_update(&call.tool_input),
            _ => {}
        }
        if is_silent(tool) || is_edit(tool) {
            return;
        }
        self.close_message(by, bus);
        let row = self.started(by, tool, &call.tool_input, named);
        bus.publish_trace(row.clone());
        self.tools.start(by, call, row);
    }

    pub(super) fn refused(&mut self, by: &Agent, call: &ToolCall, bus: &EventBus) {
        if is_silent(&call.tool_name) {
            return;
        }
        let row = match self.tools.end_known(call.tool_use_id.as_deref()) {
            Some(row) => row,
            None => {
                let row = self.started(by, &call.tool_name, &call.tool_input, None);
                self.tools.end(call.tool_use_id.as_deref(), || row.clone())
            }
        };
        bus.publish_trace(settled(row, Outcome::Failed(NOT_ALLOWED.to_owned())));
    }

    fn started(&self, by: &Agent, tool: &str, input: &Value, named: Option<&str>) -> TraceEvent {
        if tool == "Bash" {
            let command = input
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or_default();
            return self
                .trace_by(by, TraceKind::Command, summary(tool, input, named))
                .with_payload(TracePayload::Command {
                    command: command.to_owned(),
                    exit_code: None,
                    output: String::new(),
                });
        }
        if is_letter(tool) {
            return self.letter(by, input);
        }
        let kind = if is_subagent(tool) {
            TraceKind::Subagent
        } else {
            TraceKind::ToolCall
        };
        self.trace_by(by, kind, summary(tool, input, named))
            .with_payload(TracePayload::Tool {
                tool: tool_label(tool),
                input: kept(tool, input).into_owned(),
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

    fn ended(&mut self, by: &Agent, tool: &str, input: &Value, id: Option<&str>) -> TraceEvent {
        let unheard = self.started(by, tool, input, None);
        self.tools.end(id, || unheard)
    }

    pub(super) fn tool_finished(
        &mut self,
        by: &Agent,
        tool: &str,
        input: &Value,
        id: Option<&str>,
        response: &Value,
        bus: &EventBus,
    ) {
        self.permission_settled(by, tool, input, PermissionDecision::AllowOnce, bus);
        if tool == QUESTION_TOOL {
            self.questions_answered(by, response, bus);
            return;
        }
        if is_edit(tool) {
            self.edited(by, input, response, bus);
            return;
        }
        if is_silent(tool) {
            return;
        }
        let mut row = self.ended(by, tool, input, id);
        let said = output(response, OUTPUT_LIMIT);
        if is_letter(tool) {
            self.letter_went(&mut row, input, id, response);
        }
        if is_subagent(tool)
            && let Some(launched) = response.get("agentId").and_then(Value::as_str)
        {
            let apart = response.get("status").and_then(Value::as_str) == Some(LAUNCHED);
            self.joins(launched, by, input, &row, id);
            self.crew.launched(launched, row.id, apart);
            if let Some(used) = used_by(response) {
                let model = response.get("resolvedModel").and_then(Value::as_str);
                self.agent_spent(launched, model, used, bus);
            }
            if !apart {
                self.came_back(launched, response, &said, bus);
            }
        }
        bus.publish_trace(settled(row, Outcome::of(response, said)));
    }

    pub(super) fn agent_spent(&self, id: &str, model: Option<&str>, used: Used, bus: &EventBus) {
        let spent = AgentSpent {
            agent_id: id.to_owned(),
            kind: self.crew.signature(id).0.to_owned(),
            model: model.map(str::to_owned),
            last_context_tokens: used.tokens,
            tool_calls: used.tools,
            milliseconds: used.milliseconds,
        };
        bus.publish(BusEvent::AgentSpent(self.session.id, Arc::new(spent)));
    }

    fn joins(
        &mut self,
        id: &str,
        by: &Agent,
        input: &Value,
        launch: &TraceEvent,
        call: Option<&str>,
    ) {
        let known = self.crew.signature(id).1;
        let name = input.get("name").and_then(Value::as_str);
        self.roster.launched(id, by, name, call);
        self.roster
            .stood_under(id, known.filter(|under| *under != launch.id));
    }

    pub(super) fn tool_failed(
        &mut self,
        by: &Agent,
        tool: &str,
        input: &Value,
        id: Option<&str>,
        error: &Value,
        bus: &EventBus,
    ) {
        self.permission_settled(by, tool, input, PermissionDecision::Deny, bus);
        if is_silent(tool) {
            return;
        }
        let said = output(error, OUTPUT_LIMIT);
        let row = self.ended(by, tool, input, id);
        bus.publish_trace(settled(row, Outcome::Failed(said)));
    }

    fn edited(&mut self, by: &Agent, input: &Value, response: &Value, bus: &EventBus) {
        let change = file_change(input, response);
        if change.path.is_empty() {
            return;
        }
        let verb = if change.created { "Create" } else { "Edit" };
        let event = self
            .trace_by(
                by,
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
        self.close_message(by, bus);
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

    pub(super) fn denied_by_claude(&mut self, by: &Agent, call: &ToolCall, bus: &EventBus) {
        let tool = deeds::label(&call.tool_name);
        let what = detail(&call.tool_name, &call.tool_input);
        let event = self
            .trace_by(
                by,
                TraceKind::Permission,
                in_brief(Told::AutoDidNotAllow {
                    tool: tool.clone(),
                    what: what.clone(),
                }),
            )
            .with_payload(TracePayload::Permission {
                request_id: refused_by_claude(call.tool_use_id.as_deref().unwrap_or(&tool)),
                tool,
                detail: what,
                asked: None,
                decision: Some(PermissionDecision::Deny),
            });
        bus.publish_trace(event.finished());
        if let Some(row) = self.tools.end_known(call.tool_use_id.as_deref()) {
            let refused = Outcome::Failed(NOT_ALLOWED.to_owned());
            bus.publish_trace(settled(row, refused));
        }
    }
}
