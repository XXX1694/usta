use std::sync::Arc;

use ade_words::Told;
use chrono::{DateTime, Utc};
use serde_json::Value;

use super::item::TimelineItem;
use super::label::event_label;
use super::row::{RowKind, RowLabel};
use super::rows::Rows;
use crate::ids::EventId;
use crate::team::launched_agent;
use crate::trace::{PermissionDecision, ToolStatus, TraceEvent, TraceKind, TracePayload};

const ROWS_KEPT: usize = 40;
const DEFAULT_KIND: &str = "general-purpose";
const WENT_APART: &str = "async_launched";
const FAILURES: [&str; 4] = ["failed", "stopped", "killed", "cancelled"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentState {
    Working,
    Waiting,
    Done,
    Failed,
    Stopped,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ending {
    state: SubagentState,
    at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Subagent {
    key: EventId,
    kind: String,
    agent_id: Option<String>,
    launch: Option<Arc<TraceEvent>>,
    report: Option<Arc<TraceEvent>>,
    rows: Rows,
    steps: usize,
    asks: Vec<EventId>,
    denied: Vec<EventId>,
    started_at: DateTime<Utc>,
    heard_at: DateTime<Utc>,
    ending: Option<Ending>,
}

pub(crate) fn is_launch(event: &TraceEvent) -> bool {
    event.kind == TraceKind::Subagent && matches!(event.payload, TracePayload::Tool { .. })
}

fn is_message(event: &TraceEvent) -> bool {
    event.kind == TraceKind::Subagent && event.is_about(&Told::MessageFromASubagent)
}

fn is_report(event: &TraceEvent) -> bool {
    event.kind == TraceKind::Subagent && !is_launch(event) && !is_message(event)
}

pub(crate) fn was_denied(event: &TraceEvent) -> bool {
    matches!(
        event.payload,
        TracePayload::Permission {
            decision: Some(PermissionDecision::Deny),
            ..
        }
    )
}

impl Subagent {
    pub(super) fn launched(launch: Arc<TraceEvent>) -> Self {
        let kind = input_text(&launch, "subagent_type").unwrap_or(DEFAULT_KIND);
        let mut subagent = Self::new(launch.id, kind.to_owned(), launch.started_at);
        subagent.hear(launch);
        subagent
    }

    pub(super) fn unannounced(key: EventId, first: Arc<TraceEvent>) -> Self {
        let mut subagent = Self::new(key, first.agent.clone(), first.started_at);
        subagent.hear(first);
        subagent
    }

    fn new(key: EventId, kind: String, started_at: DateTime<Utc>) -> Self {
        Self {
            key,
            kind,
            agent_id: None,
            launch: None,
            report: None,
            rows: Rows::default(),
            steps: 0,
            asks: Vec::new(),
            denied: Vec::new(),
            started_at,
            heard_at: started_at,
            ending: None,
        }
    }

    pub fn key(&self) -> EventId {
        self.key
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn agent_id(&self) -> Option<&str> {
        self.agent_id.as_deref()
    }

    pub fn task(&self) -> Option<&str> {
        let launch = self.launch.as_ref()?;
        Some(launch.summary.as_str()).filter(|task| !task.is_empty())
    }

    pub fn steps(&self) -> usize {
        self.steps
    }

    pub fn denied(&self) -> usize {
        self.denied.len()
    }

    pub fn items(&self) -> &[TimelineItem] {
        self.rows.items()
    }

    pub fn trimmed(&self) -> u64 {
        self.rows.trimmed()
    }

    pub fn started_at(&self) -> DateTime<Utc> {
        self.started_at
    }

    pub fn ended_at(&self) -> Option<DateTime<Utc>> {
        self.ending.map(|ending| ending.at)
    }

    pub fn heard_at(&self) -> DateTime<Utc> {
        self.heard_at
    }

    pub fn is_open(&self) -> bool {
        self.ending.is_none()
    }

    pub fn state(&self) -> SubagentState {
        match self.ending {
            Some(ending) => ending.state,
            None if self.asks.is_empty() => SubagentState::Working,
            None => SubagentState::Waiting,
        }
    }

    pub fn doing(&self) -> Option<RowLabel> {
        let step = self.items().iter().rev().find_map(|item| match item {
            TimelineItem::Row(row) => row.events().last(),
            _ => None,
        })?;
        Some(event_label(RowKind::of(step)?, step))
    }

    pub fn report(&self) -> Option<(EventId, &str)> {
        if self.state() == SubagentState::Stopped {
            return None;
        }
        let (event, said) = match &self.report {
            Some(report) => (report, text_of(report)),
            None => {
                let launch = self.launch.as_ref().filter(|launch| !went_apart(launch))?;
                (launch, output_of(launch)?)
            }
        };
        let said = said.trim();
        (!said.is_empty()).then_some((event.id, said))
    }

    pub(super) fn event(&self, id: EventId) -> Option<&Arc<TraceEvent>> {
        [&self.launch, &self.report]
            .into_iter()
            .flatten()
            .find(|event| event.id == id)
            .or_else(|| self.rows.event(id))
    }

    pub(super) fn first_event(&self) -> Option<&Arc<TraceEvent>> {
        let step = || self.items().iter().find_map(TimelineItem::first_event);
        let first = self.launch.as_ref().or_else(step);
        first.or(self.report.as_ref())
    }

    pub(super) fn weight(&self) -> usize {
        1 + self.items().iter().map(TimelineItem::weight).sum::<usize>()
    }

    pub(super) fn event_ids(&self) -> Vec<EventId> {
        let own = [&self.launch, &self.report].into_iter().flatten();
        let steps = self.items().iter().flat_map(TimelineItem::event_ids);
        std::iter::once(self.key)
            .chain(own.map(|event| event.id))
            .chain(steps)
            .collect()
    }

    pub(super) fn events_of(&self, kind: RowKind) -> Vec<&Arc<TraceEvent>> {
        self.items()
            .iter()
            .flat_map(|item| item.events_of(kind))
            .collect()
    }

    pub(super) fn hear(&mut self, event: Arc<TraceEvent>) {
        let at = event.finished_at.unwrap_or(event.started_at);
        self.heard_at = self.heard_at.max(at);
        if self.agent_id.is_none() {
            self.agent_id = agent_of(&event);
        }
        if event.id == self.key {
            self.ending = launch_ending(&event).or(self.ending);
            self.launch = Some(event);
        } else if is_report(&event) {
            self.reported(event);
        } else {
            self.step(event);
        }
    }

    fn reported(&mut self, report: Arc<TraceEvent>) {
        self.asks.clear();
        self.ending = Some(Ending {
            state: verdict(&report),
            at: report.started_at,
        });
        let says_less = text_of(&report) == report.summary && self.report.is_some();
        if !says_less {
            self.report = Some(report);
        }
    }

    fn step(&mut self, event: Arc<TraceEvent>) {
        if self.rows.position(event.id).is_none() {
            if self.ending.is_some_and(|last| event.started_at > last.at) {
                self.ending = None;
            }
            if is_message(&event) {
                self.rows.add(event.id, TimelineItem::Text(event));
                return;
            }
            self.steps += usize::from(RowKind::of(&event).is_some());
        }
        self.counts_a_refusal(&event);
        if event.kind == TraceKind::Error {
            self.ending = Some(Ending {
                state: SubagentState::Failed,
                at: event.started_at,
            });
        }
        self.rows.place(event);
        self.rows.keep_last(ROWS_KEPT);
    }

    pub(super) fn asked(&mut self, event: &TraceEvent) {
        self.asks.retain(|asked| *asked != event.id);
        self.heard_at = self.heard_at.max(event.started_at);
        if event.awaits_user() {
            self.asks.push(event.id);
        }
        self.counts_a_refusal(event);
    }

    fn counts_a_refusal(&mut self, event: &TraceEvent) {
        if was_denied(event) && !self.denied.contains(&event.id) {
            self.denied.push(event.id);
        }
    }

    pub(super) fn is_unannounced(&self) -> bool {
        self.launch.is_none()
    }

    pub(super) fn holds_the_turn(&self) -> bool {
        self.launch
            .as_ref()
            .is_some_and(|launch| launch.is_running())
    }

    pub(super) fn end_with_its_launch(&mut self, at: DateTime<Utc>) {
        self.asks.clear();
        self.ending = Some(Ending {
            state: SubagentState::Done,
            at,
        });
    }

    pub(super) fn leave(&mut self) -> bool {
        if self.ending.is_some() || self.holds_the_turn() {
            return false;
        }
        self.asks.clear();
        self.ending = Some(Ending {
            state: SubagentState::Left,
            at: self.heard_at,
        });
        true
    }
}

fn launch_ending(launch: &TraceEvent) -> Option<Ending> {
    let at = launch.finished_at?;
    let TracePayload::Tool { status, .. } = &launch.payload else {
        return None;
    };
    let state = match status {
        ToolStatus::Failed
            if output_of(launch).and_then(Told::exactly) == Some(Told::Interrupted) =>
        {
            SubagentState::Stopped
        }
        ToolStatus::Failed => SubagentState::Failed,
        _ if went_apart(launch) => return None,
        _ => SubagentState::Done,
    };
    Some(Ending { state, at })
}

fn text_of(event: &TraceEvent) -> &str {
    match &event.payload {
        TracePayload::Text { text } | TracePayload::Report { text, .. } => text,
        _ => &event.summary,
    }
}

fn output_of(event: &TraceEvent) -> Option<&str> {
    match &event.payload {
        TracePayload::Tool { output, .. } => output.as_deref(),
        _ => None,
    }
}

fn went_apart(launch: &TraceEvent) -> bool {
    output_of(launch)
        .filter(|said| said.starts_with('{') && said.contains(WENT_APART))
        .is_some_and(|said| match serde_json::from_str::<Value>(said) {
            Ok(said) => said.get("status").and_then(Value::as_str) == Some(WENT_APART),
            Err(_) => true,
        })
}

fn input_text<'a>(launch: &'a TraceEvent, key: &str) -> Option<&'a str> {
    match &launch.payload {
        TracePayload::Tool { input, .. } => input
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty()),
        _ => None,
    }
}

pub(crate) fn failed_by_its_report(summary: &str) -> bool {
    let ending = summary
        .rsplit_once('"')
        .map_or(summary, |(_, ending)| ending);
    ending
        .split_whitespace()
        .any(|word| FAILURES.contains(&word.trim_matches([':', ',', '.'])))
}

fn agent_of(event: &TraceEvent) -> Option<String> {
    if is_launch(event) {
        return launched_agent(output_of(event)?);
    }
    let told = || match &event.payload {
        TracePayload::Report { agent, .. } => agent.clone(),
        _ => None,
    };
    event.agent_id.clone().or_else(told)
}

fn verdict(report: &TraceEvent) -> SubagentState {
    if report.is_about(&Told::EndedWithoutAReport) {
        SubagentState::Left
    } else if failed_by_its_report(&report.summary) {
        SubagentState::Failed
    } else {
        SubagentState::Done
    }
}
