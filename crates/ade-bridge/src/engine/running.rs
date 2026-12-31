use std::collections::VecDeque;

use ade_core::deeds::{self, Tense};
use ade_core::{Delivery, EventBus, EventId, ToolStatus, TraceEvent, TracePayload};
use ade_words::{Tongue, said_in};
use chrono::{DateTime, Utc};
use serde_json::Value;

use super::asks::NOT_ALLOWED;
use crate::agent::{Agent, Whose};
use crate::describe::is_subagent;
use crate::event::ToolCall;

const EXIT_CODE: &str = "Exit code ";
const FAILED: i32 = 1;
const REMEMBERED: usize = 64;
const DEFAULT_KIND: &str = "general-purpose";

struct Running {
    by: Agent,
    id: String,
    tool: String,
    input: Value,
    row: TraceEvent,
}

#[derive(Default)]
pub(super) struct Tools {
    running: Vec<Running>,
    ended: VecDeque<(String, TraceEvent)>,
}

pub(super) enum Outcome {
    Done(String),
    Launched(String),
    Failed(String),
    Unheard,
}

pub(super) fn goes_on_in_the_background(response: &Value) -> bool {
    match response.get("backgroundTaskId") {
        None | Some(Value::Null) => false,
        Some(Value::String(task)) => !task.is_empty(),
        Some(_) => true,
    }
}

impl Outcome {
    pub(super) fn of(response: &Value, said: String) -> Self {
        match goes_on_in_the_background(response) {
            true => Outcome::Launched(said),
            false => Outcome::Done(said),
        }
    }
}

impl Tools {
    pub(super) fn start(&mut self, by: &Agent, call: &ToolCall, row: TraceEvent) {
        if let Some(id) = call.tool_use_id.clone() {
            self.running.push(Running {
                by: by.clone(),
                id,
                tool: call.tool_name.clone(),
                input: call.tool_input.clone(),
                row,
            });
        }
    }

    pub(super) fn is_busy(&self, by: &Agent) -> bool {
        self.running.iter().any(|known| known.by == *by)
    }

    pub(super) fn goes_on(&self, by: &Agent) -> Option<(&str, &Value, DateTime<Utc>)> {
        let known = self.running.iter().rev().find(|known| known.by == *by)?;
        Some((&known.tool, &known.input, known.row.started_at))
    }

    pub(super) fn has_ended(&self, id: Option<&str>) -> bool {
        id.is_some_and(|id| self.ended.iter().any(|(ended, _)| ended == id))
    }

    pub(super) fn launches(&self, kind: &str) -> Vec<EventId> {
        self.running
            .iter()
            .filter(|known| is_subagent(&known.tool))
            .filter(|known| {
                let wanted = known.input.get("subagent_type").and_then(Value::as_str);
                wanted.unwrap_or(DEFAULT_KIND) == kind
            })
            .map(|known| known.row.id)
            .collect()
    }

    pub(super) fn end(
        &mut self,
        id: Option<&str>,
        unheard: impl FnOnce() -> TraceEvent,
    ) -> TraceEvent {
        if let Some(row) = self.end_known(id) {
            return row;
        }
        let Some(id) = id else {
            return unheard();
        };
        if let Some((_, row)) = self.ended.iter().find(|(ended, _)| ended == id) {
            return row.clone();
        }
        let row = unheard();
        self.keep(id.to_owned(), row.clone());
        row
    }

    pub(super) fn end_known(&mut self, id: Option<&str>) -> Option<TraceEvent> {
        let at = self
            .running
            .iter()
            .position(|known| Some(known.id.as_str()) == id)?;
        let tool = self.running.remove(at);
        Some(self.remember(tool))
    }

    pub(super) fn end_same(&mut self, by: &Agent, tool: &str, input: &Value) -> Option<TraceEvent> {
        let at = self
            .running
            .iter()
            .position(|known| known.by == *by && known.tool == tool && known.input == *input)?;
        let tool = self.running.remove(at);
        Some(self.remember(tool))
    }

    pub(super) fn end_refused(&mut self, by: &Agent, tool: &str, input: &Value, bus: &EventBus) {
        if let Some(row) = self.end_same(by, tool, input) {
            bus.publish_trace(settled(row, Outcome::Failed(NOT_ALLOWED.to_owned())));
        }
    }

    pub(super) fn end_all(&mut self, whose: Whose<'_>) -> Vec<TraceEvent> {
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.running)
            .into_iter()
            .partition(|tool| whose.covers(&tool.by));
        self.running = kept;
        gone.into_iter().map(|tool| self.remember(tool)).collect()
    }

    fn remember(&mut self, tool: Running) -> TraceEvent {
        self.keep(tool.id, tool.row.clone());
        tool.row
    }

    fn keep(&mut self, id: String, row: TraceEvent) {
        if self.ended.len() == REMEMBERED {
            self.ended.pop_front();
        }
        self.ended.push_back((id, row));
    }
}

fn code_in(said: &str) -> i32 {
    let told = said.strip_prefix(EXIT_CODE).unwrap_or_default();
    let ends = told.find(|sign: char| !sign.is_ascii_digit());
    let code = told[..ends.unwrap_or(told.len())].parse().unwrap_or(FAILED);
    if code == 0 { FAILED } else { code }
}

pub(super) fn settled(row: TraceEvent, outcome: Outcome) -> TraceEvent {
    let (code, done, said) = match outcome {
        Outcome::Done(said) => (Some(0), ToolStatus::Completed, Some(said)),
        Outcome::Launched(said) => (None, ToolStatus::Completed, Some(said)),
        Outcome::Failed(said) => (Some(code_in(&said)), ToolStatus::Failed, Some(said)),
        Outcome::Unheard => (None, ToolStatus::Completed, None),
    };
    let payload = match row.payload.clone() {
        TracePayload::Command { command, .. } => TracePayload::Command {
            command,
            exit_code: code,
            output: said.unwrap_or_default(),
        },
        TracePayload::Tool { tool, input, .. } => TracePayload::Tool {
            tool,
            input,
            output: said,
            status: done,
        },
        TracePayload::Letter {
            to, member, text, ..
        } if done == ToolStatus::Failed => TracePayload::Letter {
            to,
            member,
            text,
            delivery: Delivery::lost(said.as_deref().unwrap_or_default()),
        },
        other => other,
    };
    let mut row = row;
    if let TracePayload::Tool { tool, input, .. } = &payload
        && deeds::of(tool).is_some()
    {
        let tense = match done {
            ToolStatus::Failed => Tense::Asked,
            _ => Tense::Done,
        };
        row.summary = said_in(Tongue::English, || {
            let known = row.deed_in(tense);
            known.unwrap_or_else(|| deeds::retold(tool, &row.summary, input, tense))
        });
    }
    row.with_payload(payload).finished()
}
