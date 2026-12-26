use ade_core::enclosed::told;
use ade_core::{AgentStatus, EventBus, Line, SessionTask, TaskState, TraceKind, TracePayload};
use ade_words::{Told, Tongue, said_in};
use serde_json::Value;

use super::Live;
use super::afterwards::End;
use super::running::goes_on_in_the_background;
use crate::agent::Agent;
use crate::describe::{first_line, said_line, shorten};
use crate::event::{HookEvent, HookKind};
use crate::paste::without_paste_marks;
use crate::report::{Report, reports_in};
use crate::status::StatusLine;
use crate::trouble::Failure;

const TITLE: usize = 72;
const SUMMARY: usize = 120;
const DENIED: &str = "permission_denied";

fn key_of(id: &Value) -> String {
    match id {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

impl Live {
    pub(super) fn handle(&mut self, event: HookEvent, bus: &EventBus) {
        if let Some(surprise) = self.absorb(&event.common) {
            bus.publish_trace(self.trace(TraceKind::Error, surprise).finished());
        }
        let by = Agent::of(&event.common);
        match event.kind {
            HookKind::SessionStart { source } => {
                if matches!(source.as_str(), "startup" | "resume") {
                    self.session.commands_left_running = 0;
                    self.session.counts_from = Some(ade_core::time::now());
                }
                if source == "clear" {
                    self.session.cleared_at = Some(ade_core::time::now());
                    self.starts_clean();
                }
                if source != "compact"
                    && !self.session.agent_status.is_ended()
                    && self.session.agent_status != AgentStatus::Working
                {
                    self.session.does(match source.as_str() {
                        "resume" => Told::Resumed,
                        "clear" => Told::ConversationCleared,
                        _ => Told::NoMessagesYet,
                    });
                }
            }
            HookKind::UserPromptSubmit { prompt } => self.prompt(&prompt, bus),
            HookKind::PreToolUse(call) => self.tool_started(&by, &call, bus),
            HookKind::PostToolUse {
                tool_name,
                tool_input,
                tool_use_id,
                tool_response,
                ..
            } => {
                self.tool_finished(
                    &by,
                    &tool_name,
                    &tool_input,
                    tool_use_id.as_deref(),
                    &tool_response,
                    bus,
                );
                if goes_on_in_the_background(&tool_response) {
                    self.session.commands_left_running += 1;
                }
                self.call_is_over(tool_use_id.as_deref());
                self.a_step_is_over(&by);
                self.a_tool_worked(&by, &tool_name, &tool_input, bus);
                self.reads_what_others_wrote(&tool_name, &tool_input);
            }
            HookKind::PostToolUseFailure {
                tool_name,
                tool_input,
                tool_use_id,
                error,
                ..
            } => {
                self.tool_failed(
                    &by,
                    &tool_name,
                    &tool_input,
                    tool_use_id.as_deref(),
                    &error,
                    bus,
                );
                self.call_is_over(tool_use_id.as_deref());
                self.a_step_is_over(&by);
                self.a_tool_failed(&by, &tool_name, &tool_input, &error, bus);
            }
            HookKind::PermissionDenied(call) => {
                self.denied_by_claude(&by, &call, bus);
                self.a_step_is_over(&by);
            }
            HookKind::Notification {
                message,
                notification_type,
            } => {
                self.hears_that_it_passed(&notification_type);
                let asks = match notification_type.as_str() {
                    "agent_needs_input" | "elicitation_dialog" | "elicitation_url_dialog" => true,
                    "permission_prompt" => !self.asks_already(),
                    _ => false,
                };
                if asks {
                    self.asks_in_the_terminal(&message);
                }
            }
            HookKind::MessageDisplay {
                message_id,
                index,
                last,
                delta,
                ..
            } => {
                if by.is_main() {
                    self.display(&message_id, index, last, delta, bus);
                }
            }
            HookKind::Stop {
                last_assistant_message,
                background_tasks,
                ..
            } => {
                self.count_the_crew(&background_tasks, bus);
                self.stopped(last_assistant_message.as_deref(), bus);
            }
            HookKind::StopFailure {
                error,
                error_details,
                last_assistant_message,
            } => {
                let failure = Failure {
                    code: &error,
                    details: &error_details,
                    said: last_assistant_message.as_deref(),
                };
                self.stop_failed(&by, &failure, bus);
            }
            HookKind::SubagentStart => self.subagent_started(&by),
            HookKind::SubagentStop {
                last_assistant_message,
                ..
            } => {
                let worked = matches!(&by, Agent::Sub(id) if self.crew.is_on_duty(id));
                self.subagent_stopped(&by, bus);
                self.hands_in(&by, last_assistant_message.as_deref(), worked, bus);
                self.whispers(&by, last_assistant_message.as_deref(), worked, bus);
            }
            HookKind::TeammateIdle { teammate_name } => {
                self.teammate_rests(&by, &teammate_name, bus);
            }
            HookKind::TaskCreated {
                task_id,
                task_subject,
                ..
            } if by.is_main() => self.task(&task_id, &task_subject, TaskState::Pending),
            HookKind::TaskCompleted {
                task_id,
                task_subject,
            } if by.is_main() => self.task(&task_id, &task_subject, TaskState::Done),
            HookKind::PreCompact { trigger } if by.is_main() => self.compacting(&trigger),
            HookKind::PostCompact if by.is_main() => self.compacted(),
            HookKind::Interrupt { reason } => {
                let end = match reason == DENIED {
                    true => End::Denied,
                    false => End::Interrupted,
                };
                self.interrupted(&by, end, bus);
            }
            HookKind::SessionEnd { .. } => {
                self.leave(bus);
                if matches!(
                    self.session.agent_status,
                    AgentStatus::Working | AgentStatus::NeedsYou
                ) {
                    self.rest(Told::ConversationClosed);
                }
            }
            HookKind::InstructionsLoaded(_)
            | HookKind::TaskCreated { .. }
            | HookKind::TaskCompleted { .. }
            | HookKind::PreCompact { .. }
            | HookKind::PostCompact
            | HookKind::CwdChanged
            | HookKind::PostToolBatch
            | HookKind::PermissionRequest { .. }
            | HookKind::Other => {}
        }
    }

    fn subagent_started(&mut self, by: &Agent) {
        if let Agent::Sub(id) = by {
            self.forget_those_who_left_long_ago();
            let launches = self.tools.launches(self.crew.signature(id).0);
            self.crew.launched_by_one_of(id, &launches);
            self.roster.begins(id, None);
            self.crew.works(id);
            self.show_crew();
        }
    }

    fn reported(&mut self, reports: Vec<Report>, bus: &EventBus) {
        self.drop_checks(bus);
        self.close_message(&Agent::Main, bus);
        if self.session.agent_status != AgentStatus::Working {
            self.leaves_what_was_said_behind();
            self.session.turn_started_at = Some(ade_core::time::now());
        }
        for report in reports {
            let known = self.roster.found(&report.task).map(str::to_owned);
            let known = known.or_else(|| {
                let is_known = self.crew.knows(&report.task);
                is_known.then(|| report.task.clone())
            });
            let by = known.map_or(Agent::Main, Agent::Sub);
            if let (Some(used), Agent::Sub(id)) = (report.used, &by) {
                self.agent_spent(id, None, used, bus);
            }
            let late = matches!(&by, Agent::Sub(id) if report.handed_back
                && self.crew.is_on_duty(id)
                && self.roster.owes_the_words_of_a_past_round(id));
            let went_on = self
                .roster
                .went_on_since(&report.task, report.call.as_deref());
            if report.is_final() && !went_on && !late {
                self.subagent_stopped(&by, bus);
            }
            let sender = report.task.clone();
            let Some(mut row) = self.report_row(&by, report, late) else {
                continue;
            };
            if by.is_main() {
                row.agent = sender;
            }
            bus.publish_trace(row);
        }
        self.announce_turn();
    }

    fn prompt(&mut self, prompt: &str, bus: &EventBus) {
        if let Some(reports) = reports_in(prompt) {
            self.reported(reports, bus);
            return;
        }
        self.turn_is_past(&Agent::Main, bus);
        self.drop_checks(bus);
        self.gate_tries = 0;
        self.said_since_the_prompt = false;
        self.session.stopped_at = None;
        self.close_message(&Agent::Main, bus);
        self.leaves_what_was_said_behind();
        self.session.turn_started_at = Some(ade_core::time::now());
        self.leave_the_plan_behind();
        let prompt = without_paste_marks(prompt);
        self.asked = Some(prompt.clone());
        let written = said_in(Tongue::English, || told(&prompt));
        let event = self
            .trace(TraceKind::Prompt, first_line(&written, SUMMARY))
            .with_payload(TracePayload::Text {
                text: prompt.clone(),
            });
        bus.publish_trace(event.finished());
        if self.session.prompt.is_empty() {
            self.session.title = first_line(&written, TITLE);
            self.session.prompt = prompt;
        }
        self.wake();
        self.announce_turn();
    }

    fn stopped(&mut self, last: Option<&str>, bus: &EventBus) {
        if self.compaction.is_some() {
            self.rest_as_before();
            return;
        }
        self.goes_well();
        self.turn_is_past(&Agent::Main, bus);
        self.conclude(last, bus);
        let said = last.map(|last| said_line(last, SUMMARY));
        self.end_turn(
            said.filter(|said| !said.is_empty())
                .map_or_else(|| Told::Finished.into(), Line::from),
        );
    }

    pub(super) fn task(&mut self, id: &Value, subject: &str, state: TaskState) {
        let key = key_of(id);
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
            Some(task) => {
                task.state = state;
                task.is_current = true;
            }
            None => {
                let mut task = SessionTask::new(title);
                task.state = state;
                self.session.tasks.push(task);
            }
        }
    }

    fn leave_the_plan_behind(&mut self) {
        let tasks = &mut self.session.tasks;
        tasks.retain(|task| task.state != TaskState::Done);
        for task in tasks {
            task.is_current = false;
        }
    }

    pub(super) fn drop_task(&mut self, id: &Value) {
        if let Some(title) = self.task_ids.remove(&key_of(id)) {
            self.session.tasks.retain(|task| task.title != title);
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
        self.session.spent = status.spent().or(self.session.spent.take());
        if let Some(model) = status.model_name() {
            self.session.model = Some(model.to_owned());
        }
        self.session.effort = status.effort.or(self.session.effort);
        self.session.pr = status.pr();
        if let Some(name) = status
            .session_name
            .as_deref()
            .filter(|name| !name.is_empty())
        {
            self.session.title = shorten(name, TITLE);
        }
    }
}
