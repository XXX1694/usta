use ade_words::{self as say, Told};
use chrono::{DateTime, SubsecRound, Utc};
use serde_json::Value;

use super::naming::{Called, called};
use crate::ids::EventId;
use crate::letter::Letter;
use crate::session::GateStatus;
use crate::timeline::{RowKind, RowLabel, event_label, failed_by_its_report, is_launch};
use crate::toll::Toll;
use crate::trace::{
    PermissionDecision, QuestionAnswer, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use crate::trouble::Cause;

const APART: &str = "async_launched";
const ANY_KIND: &str = "general-purpose";
const MILLIS: u16 = 3;
const MOST_SAID: usize = 600;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: EventId,
    pub by: Option<EventId>,
    pub agent: String,
    pub agent_id: Option<String>,
    pub from: DateTime<Utc>,
    pub until: Option<DateTime<Utc>>,
    pub what: What,
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Launch(Launch),
    Step(Step),
    Letter(Letter),
    Report(Report),
    Ask(Ask),
    Fault(Fault),
    Said(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub why: String,
    pub stops: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub kind: String,
    pub name: Option<String>,
    pub task: String,
    pub prompt: Option<String>,
    pub agent: Option<String>,
    pub back: Back,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Back {
    NotYet,
    Apart,
    With(String),
    Failed(String),
    Stopped,
}

impl Launch {
    pub fn said_back(&self) -> Option<&str> {
        match &self.back {
            Back::With(said) | Back::Failed(said) => Some(said),
            Back::NotYet | Back::Apart | Back::Stopped => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub kind: RowKind,
    pub now: RowLabel,
    pub done: RowLabel,
    pub failed: bool,
    pub edit: Option<Edit>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub path: String,
    pub added: u32,
    pub removed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub text: String,
    pub failed: bool,
    pub left: bool,
    pub agent: Option<String>,
    pub under: Option<EventId>,
    pub toll: Option<Toll>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Open,
    Given,
    Refused,
    Dropped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub what: String,
    pub is_question: bool,
    pub answer: Answer,
}

pub(super) fn whole(at: DateTime<Utc>) -> DateTime<Utc> {
    at.trunc_subsecs(MILLIS)
}

impl Entry {
    pub(super) fn of(event: &TraceEvent) -> Option<Self> {
        let what = what_of(event)?;
        Some(Self {
            id: event.id,
            by: event.parent_id,
            agent: event.agent.clone(),
            agent_id: event.agent_id.clone(),
            from: whole(event.started_at),
            until: event.finished_at.map(whole),
            what,
        })
    }

    pub(super) fn label(&self, running: bool) -> Option<&RowLabel> {
        match &self.what {
            What::Step(step) if running => Some(&step.now),
            What::Step(step) => Some(&step.done),
            _ => None,
        }
    }

    pub fn is_step(&self) -> bool {
        matches!(self.what, What::Step(_))
    }

    pub(super) fn is_undone_by(&self, later: &Self) -> bool {
        self.until.is_some() && later.until.is_none()
    }

    pub(super) fn is_at_once(&self) -> bool {
        let has_no_length = matches!(self.what, What::Report(_) | What::Fault(_) | What::Said(_));
        has_no_length || self.until.is_some_and(|until| until <= self.from)
    }
}

fn what_of(event: &TraceEvent) -> Option<What> {
    if let Some(letter) = Letter::of(event) {
        return Some(What::Letter(letter));
    }
    if is_launch(event) {
        return Some(What::Launch(launch(event)));
    }
    match (event.kind, &event.payload) {
        (TraceKind::Subagent, _) => event.parent_id.map(|_| What::Report(report(event))),
        (TraceKind::Permission, TracePayload::Permission { decision, .. }) if event.was_asked() => {
            Some(What::Ask(Ask {
                what: event.summary.clone(),
                is_question: false,
                answer: match decision {
                    None => Answer::Open,
                    Some(PermissionDecision::Deny) => Answer::Refused,
                    Some(PermissionDecision::Cancelled | PermissionDecision::NotAsked) => {
                        Answer::Dropped
                    }
                    Some(_) => Answer::Given,
                },
            }))
        }
        (TraceKind::Question, TracePayload::Question { answer, .. }) => Some(What::Ask(Ask {
            what: event.summary.clone(),
            is_question: true,
            answer: match answer {
                None => Answer::Open,
                Some(QuestionAnswer::Chosen { .. } | QuestionAnswer::Several { .. }) => {
                    Answer::Given
                }
                Some(QuestionAnswer::Skipped) => Answer::Dropped,
            },
        })),
        (TraceKind::Error, _) => Some(What::Fault(Fault {
            why: event.said(),
            stops: Cause::told_by(&event.summary).is_some(),
        })),
        (TraceKind::Message, _) if event.parent_id.is_none() => Some(What::Said(words_of(event))),
        (TraceKind::GateCheck, TracePayload::Gate { check, status, .. }) => {
            Some(What::Step(checked(check, *status)))
        }
        (TraceKind::DeviceAction, _) if event.board_run().is_none() => None,
        _ => step(event).map(What::Step),
    }
}

fn words_of(event: &TraceEvent) -> String {
    match &event.payload {
        TracePayload::Text { text } => text.chars().take(MOST_SAID).collect(),
        _ => event.summary.clone(),
    }
}

fn input_of(event: &TraceEvent) -> &Value {
    match &event.payload {
        TracePayload::Tool { input, .. } => input,
        _ => &Value::Null,
    }
}

pub(crate) fn launched_agent(output: &str) -> Option<String> {
    let (_, rest) = output.split_once("\"agentId\":\"")?;
    let (id, _) = rest.split_once('"')?;
    (!id.is_empty()).then(|| id.to_owned())
}

fn launch(event: &TraceEvent) -> Launch {
    let input = input_of(event);
    let Called { name, task } = called(input, &event.summary);
    let kind = input.get("subagent_type").and_then(Value::as_str);
    let (output, status) = match &event.payload {
        TracePayload::Tool { output, status, .. } => (output.as_deref(), *status),
        _ => (None, ToolStatus::Running),
    };
    let said = output.unwrap_or_default();
    let went_apart = said.starts_with('{') && said.contains(APART);
    let back = match (event.finished_at, status) {
        (None, _) => Back::NotYet,
        (_, ToolStatus::Failed) if Told::exactly(said.trim()) == Some(Told::Interrupted) => {
            Back::Stopped
        }
        (_, ToolStatus::Failed) => Back::Failed(said.trim().to_owned()),
        _ if went_apart => Back::Apart,
        _ => Back::With(said.trim().to_owned()),
    };
    Launch {
        kind: kind
            .filter(|kind| !kind.is_empty())
            .unwrap_or(ANY_KIND)
            .to_owned(),
        name,
        task,
        prompt: input
            .get("prompt")
            .and_then(Value::as_str)
            .map(str::to_owned),
        agent: went_apart.then(|| launched_agent(said)).flatten(),
        back,
    }
}

fn report(event: &TraceEvent) -> Report {
    let failed = failed_by_its_report(&event.summary);
    let left = event.is_about(&Told::EndedWithoutAReport);
    match &event.payload {
        TracePayload::Report {
            agent,
            text,
            under,
            toll,
        } => Report {
            text: text.trim().to_owned(),
            failed,
            left,
            agent: agent.clone(),
            under: *under,
            toll: *toll,
        },
        TracePayload::Text { text } => Report {
            text: text.trim().to_owned(),
            failed,
            left,
            agent: None,
            under: None,
            toll: None,
        },
        _ => Report {
            text: event.summary.clone(),
            failed,
            left,
            agent: None,
            under: None,
            toll: None,
        },
    }
}

fn checked(check: &str, status: GateStatus) -> Step {
    let label = |text: &str| RowLabel {
        text: text.to_owned(),
        code: Some(check.to_owned()),
        note: None,
    };
    Step {
        kind: RowKind::Command,
        now: label(say::labels::checking()),
        done: label(say::labels::checked()),
        failed: status == GateStatus::Failed,
        edit: None,
    }
}

fn as_it_ran(event: &TraceEvent) -> TraceEvent {
    let payload = match &event.payload {
        TracePayload::Tool { tool, input, .. } => TracePayload::Tool {
            tool: tool.clone(),
            input: input.clone(),
            output: None,
            status: ToolStatus::Running,
        },
        TracePayload::Command { command, .. } => TracePayload::Command {
            command: command.clone(),
            exit_code: None,
            output: String::new(),
        },
        TracePayload::FileEdit {
            path,
            added,
            removed,
            ..
        } => TracePayload::FileEdit {
            path: path.clone(),
            added: *added,
            removed: *removed,
            diff: String::new(),
        },
        other => other.clone(),
    };
    let mut running = TraceEvent::new(
        event.session_id,
        event.stage,
        event.agent.clone(),
        event.kind,
        event.summary.clone(),
    )
    .with_payload(payload);
    running.finished_at = None;
    running
}

fn step(event: &TraceEvent) -> Option<Step> {
    let kind = RowKind::of(event)?;
    let edit = match &event.payload {
        TracePayload::FileEdit {
            path,
            added,
            removed,
            ..
        } => Some(Edit {
            path: path.clone(),
            added: *added,
            removed: *removed,
        }),
        _ => None,
    };
    let failed = match &event.payload {
        TracePayload::Command { exit_code, .. } => exit_code.is_some_and(|code| code != 0),
        TracePayload::Tool { status, .. } => *status == ToolStatus::Failed,
        _ => false,
    };
    Some(Step {
        kind,
        now: event_label(kind, &as_it_ran(event)),
        done: event_label(kind, event),
        failed,
        edit,
    })
}
