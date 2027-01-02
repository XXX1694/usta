use std::sync::Arc;

use super::label::{event_failed, event_label, merged_label, merged_parts};
use crate::deeds;
use crate::ids::EventId;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RowKind {
    Read,
    Edit,
    Command,
    Search,
    Git,
    Subagent,
    Device,
    Board,
    Redrawn,
    Letter,
    Return,
    Rule,
    Tool,
    Work,
}

impl RowKind {
    pub fn of(event: &TraceEvent) -> Option<Self> {
        match event.kind {
            TraceKind::FileEdit => Some(RowKind::Edit),
            TraceKind::Subagent => Some(RowKind::Subagent),
            TraceKind::Drawing => Some(RowKind::Redrawn),
            TraceKind::Letter => Some(RowKind::Letter),
            TraceKind::DeviceAction => Some(match event.board_run() {
                Some(_) => RowKind::Board,
                None => RowKind::Device,
            }),
            TraceKind::Command => Some(match &event.payload {
                TracePayload::Command { command, .. } if is_git(command) => RowKind::Git,
                _ => RowKind::Command,
            }),
            TraceKind::ToolCall => match &event.payload {
                TracePayload::Tool { tool, .. } if tool == deeds::OFFERS_A_RULE => {
                    Some(RowKind::Rule)
                }
                TracePayload::Tool { tool, .. } if deeds::is_silent(tool) => None,
                TracePayload::Tool { tool, .. } => Some(Self::of_tool(tool)),
                TracePayload::WentBack { .. } => Some(RowKind::Return),
                _ => Some(RowKind::Tool),
            },
            _ => None,
        }
    }

    fn of_tool(tool: &str) -> Self {
        match tool {
            "Read" | "NotebookRead" => RowKind::Read,
            "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => RowKind::Edit,
            "Grep" | "Glob" | "WebSearch" => RowKind::Search,
            "Bash" => RowKind::Command,
            "Task" | "Agent" => RowKind::Subagent,
            ours if deeds::of(ours).is_some() => RowKind::Device,
            _ => RowKind::Tool,
        }
    }

    pub fn joins(self, next: RowKind) -> bool {
        let stands_alone = |kind| {
            matches!(
                kind,
                RowKind::Subagent
                    | RowKind::Board
                    | RowKind::Redrawn
                    | RowKind::Letter
                    | RowKind::Return
                    | RowKind::Rule
            )
        };
        !stands_alone(self) && !stands_alone(next)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowLabel {
    pub text: String,
    pub code: Option<String>,
    pub note: Option<String>,
}

impl RowLabel {
    pub fn signed(mut self, subagent: Option<&str>) -> Self {
        if let Some(name) = subagent {
            self.note = Some(match self.note {
                Some(note) => format!("{name} · {note}"),
                None => name.to_owned(),
            });
        }
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolRow {
    kind: RowKind,
    key: EventId,
    events: Vec<Arc<TraceEvent>>,
}

impl ToolRow {
    pub fn of_a_call(event: Arc<TraceEvent>) -> Self {
        let kind = match RowKind::of(&event) {
            Some(RowKind::Device) => RowKind::Device,
            _ => RowKind::Tool,
        };
        Self::new(kind, event)
    }

    pub(super) fn new(kind: RowKind, event: Arc<TraceEvent>) -> Self {
        Self {
            kind,
            key: event.id,
            events: vec![event],
        }
    }

    pub(super) fn push(&mut self, kind: RowKind, event: Arc<TraceEvent>) {
        if kind != self.kind {
            self.kind = RowKind::Work;
        }
        self.events.push(event);
    }

    pub(super) fn replace(&mut self, event: Arc<TraceEvent>) {
        if let Some(known) = self.events.iter_mut().find(|known| known.id == event.id) {
            *known = event;
        }
    }

    pub fn kind(&self) -> RowKind {
        self.kind
    }

    pub fn key(&self) -> EventId {
        self.key
    }

    pub fn subagent(&self) -> Option<&str> {
        self.events.first().and_then(|event| event.subagent())
    }

    pub fn events(&self) -> &[Arc<TraceEvent>] {
        &self.events
    }

    pub fn events_of(&self, kind: RowKind) -> impl Iterator<Item = &Arc<TraceEvent>> {
        self.events
            .iter()
            .filter(move |event| RowKind::of(event) == Some(kind))
    }

    pub fn is_merged(&self) -> bool {
        self.events.len() > 1
    }

    pub fn is_running(&self) -> bool {
        self.events.iter().any(|event| event.is_running())
    }

    pub fn failures(&self) -> usize {
        self.events
            .iter()
            .filter(|event| event_failed(event))
            .count()
    }

    pub fn failed(&self) -> bool {
        self.failures() > 0
    }

    pub fn diff_stat(&self) -> (u32, u32) {
        self.events
            .iter()
            .fold((0, 0), |(added, removed), event| match &event.payload {
                TracePayload::FileEdit {
                    added: more,
                    removed: less,
                    ..
                } => (added + more, removed + less),
                _ => (added, removed),
            })
    }

    pub fn label(&self) -> RowLabel {
        match self.events.as_slice() {
            [single] => event_label(self.kind, single),
            many => merged_label(self.kind, many),
        }
    }

    pub fn parts(&self) -> Vec<String> {
        match self.events.as_slice() {
            [_] => Vec::new(),
            many => merged_parts(self.kind, many),
        }
    }
}

fn is_git(command: &str) -> bool {
    let command = command.trim_start();
    command == "git" || command.starts_with("git ") || command.starts_with("gh ")
}
