use std::sync::Arc;

use serde_json::Value;

use crate::ids::EventId;
use crate::trace::{ToolStatus, TraceEvent, TraceKind, TracePayload};

const NOTE_LIMIT: usize = 64;
const TARGET_KEYS: [&str; 8] = [
    "target",
    "file_path",
    "path",
    "pattern",
    "query",
    "command",
    "url",
    "description",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RowKind {
    Read,
    Edit,
    Command,
    Search,
    Git,
    Subagent,
    Device,
    Tool,
    Work,
}

impl RowKind {
    pub fn of(event: &TraceEvent) -> Option<Self> {
        match event.kind {
            TraceKind::FileEdit => Some(RowKind::Edit),
            TraceKind::Subagent => Some(RowKind::Subagent),
            TraceKind::DeviceAction => Some(RowKind::Device),
            TraceKind::Command => Some(match &event.payload {
                TracePayload::Command { command, .. } if is_git(command) => RowKind::Git,
                _ => RowKind::Command,
            }),
            TraceKind::ToolCall => Some(match &event.payload {
                TracePayload::Tool { tool, .. } => Self::of_tool(tool),
                _ => RowKind::Tool,
            }),
            _ => None,
        }
    }

    fn of_tool(tool: &str) -> Self {
        match tool {
            "Read" | "NotebookRead" => RowKind::Read,
            "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => RowKind::Edit,
            "Grep" | "Glob" | "WebSearch" | "ToolSearch" => RowKind::Search,
            "Bash" => RowKind::Command,
            "Task" | "Agent" => RowKind::Subagent,
            _ => RowKind::Tool,
        }
    }

    pub fn joins(self, next: RowKind) -> bool {
        self != RowKind::Subagent && next != RowKind::Subagent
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

    pub(super) fn author(&self) -> Option<EventId> {
        self.events.first().and_then(|event| event.parent_id)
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

    pub fn failed(&self) -> bool {
        self.events.iter().any(|event| event_failed(event))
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
            many => self.merged_label(many),
        }
    }

    fn merged_label(&self, events: &[Arc<TraceEvent>]) -> RowLabel {
        if self.kind == RowKind::Work {
            return work_label(events);
        }
        let mut targets: Vec<&str> = events.iter().filter_map(|event| target_of(event)).collect();
        targets.sort_unstable();
        targets.dedup();
        let distinct = targets.len().max(1);
        let text = match self.kind {
            RowKind::Read if distinct == 1 => "Read".to_owned(),
            RowKind::Read => format!("Read {distinct} files"),
            RowKind::Edit if distinct == 1 => "Edited".to_owned(),
            RowKind::Edit => format!("Edited {distinct} files"),
            RowKind::Search => format!("Ran {} searches", events.len()),
            RowKind::Device => format!("{} device actions", events.len()),
            RowKind::Command | RowKind::Git => format!("Ran {} commands", events.len()),
            RowKind::Subagent => format!("{} subagents", events.len()),
            RowKind::Tool | RowKind::Work => format!("{} tool calls", events.len()),
        };
        let code = match (self.kind, targets.as_slice()) {
            (RowKind::Read | RowKind::Edit, [only]) => Some(file_name(only).to_owned()),
            _ => None,
        };
        RowLabel {
            text,
            code,
            note: None,
        }
    }
}

fn work_label(events: &[Arc<TraceEvent>]) -> RowLabel {
    let count = |kinds: &[RowKind]| {
        events
            .iter()
            .filter(|event| RowKind::of(event).is_some_and(|kind| kinds.contains(&kind)))
            .count()
    };
    let files = |kind: RowKind| {
        let mut targets: Vec<&str> = events
            .iter()
            .filter(|event| RowKind::of(event) == Some(kind))
            .map(|event| target_of(event).unwrap_or_default())
            .collect();
        targets.sort_unstable();
        targets.dedup();
        targets.len()
    };
    let parts: Vec<String> = [
        (files(RowKind::Edit), "edited", "file", "files"),
        (
            count(&[RowKind::Command, RowKind::Git]),
            "ran",
            "command",
            "commands",
        ),
        (files(RowKind::Read), "read", "file", "files"),
        (count(&[RowKind::Search]), "ran", "search", "searches"),
        (
            count(&[RowKind::Device]),
            "made",
            "device action",
            "device actions",
        ),
        (count(&[RowKind::Tool]), "used", "tool", "tools"),
    ]
    .into_iter()
    .filter(|(number, ..)| *number > 0)
    .map(|(number, verb, one, many)| {
        let noun = if number == 1 { one } else { many };
        format!("{verb} {number} {noun}")
    })
    .collect();
    let note = events
        .iter()
        .rev()
        .find(|event| event.is_running())
        .and_then(|event| RowKind::of(event).map(|kind| event_label(kind, event)))
        .map(|label| match label.code {
            Some(code) => format!("{} {code}", label.text),
            None => label.text,
        });
    RowLabel {
        text: capitalized(&parts.join(", ")),
        code: None,
        note,
    }
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub fn event_label(kind: RowKind, event: &TraceEvent) -> RowLabel {
    let running = event.is_running();
    let target = target_of(event);
    match kind {
        RowKind::Work => {
            let own = RowKind::of(event).filter(|own| *own != RowKind::Work);
            event_label(own.unwrap_or(RowKind::Tool), event)
        }
        RowKind::Read => RowLabel {
            text: if running { "Reading" } else { "Read" }.to_owned(),
            code: target.map(|path| file_name(path).to_owned()),
            note: None,
        },
        RowKind::Edit => RowLabel {
            text: "Edited".to_owned(),
            code: target.map(|path| file_name(path).to_owned()),
            note: None,
        },
        RowKind::Search => RowLabel {
            text: if running { "Searching" } else { "Searched" }.to_owned(),
            code: target.map(str::to_owned),
            note: None,
        },
        RowKind::Command | RowKind::Git => RowLabel {
            text: if running { "Running" } else { "Ran" }.to_owned(),
            code: target.map(first_line),
            note: outcome_of(event),
        },
        RowKind::Subagent => RowLabel {
            text: event.summary.clone(),
            code: None,
            note: None,
        },
        RowKind::Device => match &event.payload {
            TracePayload::Device { action, detail, .. } => RowLabel {
                text: action.replace('_', " "),
                code: None,
                note: Some(detail.clone()),
            },
            _ => RowLabel {
                text: event.summary.clone(),
                code: None,
                note: None,
            },
        },
        RowKind::Tool => match &event.payload {
            TracePayload::Tool { tool, .. } => RowLabel {
                text: tool.clone(),
                code: target.map(first_line),
                note: None,
            },
            _ => RowLabel {
                text: event.summary.clone(),
                code: None,
                note: None,
            },
        },
    }
}

pub fn target_of(event: &TraceEvent) -> Option<&str> {
    match &event.payload {
        TracePayload::FileEdit { path, .. } => Some(path),
        TracePayload::Command { command, .. } => Some(command),
        TracePayload::Tool { input, .. } => input_target(input),
        _ => None,
    }
}

fn input_target(input: &Value) -> Option<&str> {
    match input {
        Value::String(text) => Some(text),
        Value::Object(fields) => TARGET_KEYS
            .iter()
            .find_map(|key| fields.get(*key).and_then(Value::as_str)),
        _ => None,
    }
}

fn outcome_of(event: &TraceEvent) -> Option<String> {
    let TracePayload::Command {
        exit_code, output, ..
    } = &event.payload
    else {
        return None;
    };
    let code = (*exit_code)?;
    let last = output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty());
    match last {
        Some(line) if line.chars().count() <= NOTE_LIMIT => Some(line.to_owned()),
        _ if code != 0 => Some(format!("exit {code}")),
        _ => None,
    }
}

fn event_failed(event: &TraceEvent) -> bool {
    match &event.payload {
        TracePayload::Command { exit_code, .. } => exit_code.is_some_and(|code| code != 0),
        TracePayload::Tool { status, .. } => *status == ToolStatus::Failed,
        _ => false,
    }
}

fn is_git(command: &str) -> bool {
    let command = command.trim_start();
    command == "git" || command.starts_with("git ") || command.starts_with("gh ")
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_owned()
}

pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
