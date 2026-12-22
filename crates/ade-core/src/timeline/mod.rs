mod row;

use std::collections::HashMap;
use std::sync::Arc;

pub use row::{RowKind, RowLabel, ToolRow, event_label, file_name, target_of};

use crate::ids::EventId;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

const GROUP_LIMIT: usize = 50;

#[derive(Clone, Debug, PartialEq)]
pub enum TimelineItem {
    Prompt(Arc<TraceEvent>),
    Text(Arc<TraceEvent>),
    Row(ToolRow),
    Gate(Arc<TraceEvent>),
    Permission(Arc<TraceEvent>),
    Question(Arc<TraceEvent>),
    Error(Arc<TraceEvent>),
}

impl TimelineItem {
    fn of(event: Arc<TraceEvent>) -> Option<Self> {
        match event.kind {
            TraceKind::Prompt => Some(TimelineItem::Prompt(event)),
            TraceKind::Message => Some(TimelineItem::Text(event)),
            TraceKind::GateCheck => Some(TimelineItem::Gate(event)),
            TraceKind::Permission => Some(TimelineItem::Permission(event)),
            TraceKind::Question => Some(TimelineItem::Question(event)),
            TraceKind::Error => Some(TimelineItem::Error(event)),
            _ => RowKind::of(&event).map(|kind| TimelineItem::Row(ToolRow::new(kind, event))),
        }
    }

    pub fn key(&self) -> EventId {
        match self {
            TimelineItem::Row(row) => row.key(),
            TimelineItem::Prompt(event)
            | TimelineItem::Text(event)
            | TimelineItem::Gate(event)
            | TimelineItem::Permission(event)
            | TimelineItem::Question(event)
            | TimelineItem::Error(event) => event.id,
        }
    }

    pub fn is_prompt(&self) -> bool {
        matches!(self, TimelineItem::Prompt(_))
    }

    pub fn awaits_user(&self) -> bool {
        match self {
            TimelineItem::Permission(event) => matches!(
                event.payload,
                TracePayload::Permission { decision: None, .. }
            ),
            TimelineItem::Question(event) => {
                matches!(event.payload, TracePayload::Question { answer: None, .. })
            }
            _ => false,
        }
    }

    fn replace(&mut self, event: Arc<TraceEvent>) {
        match self {
            TimelineItem::Row(row) => row.replace(event),
            TimelineItem::Prompt(known)
            | TimelineItem::Text(known)
            | TimelineItem::Gate(known)
            | TimelineItem::Permission(known)
            | TimelineItem::Question(known)
            | TimelineItem::Error(known) => *known = event,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineChange {
    Added { at: usize },
    Changed { at: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    pub hunks: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Timeline {
    items: Vec<TimelineItem>,
    positions: HashMap<EventId, usize>,
    outputs_revision: u64,
    trimmed: u64,
}

impl Timeline {
    pub fn from_events(events: impl IntoIterator<Item = Arc<TraceEvent>>) -> Self {
        let mut timeline = Self::default();
        for event in events {
            timeline.apply(event);
        }
        timeline
    }

    pub fn items(&self) -> &[TimelineItem] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn outputs_revision(&self) -> u64 {
        self.outputs_revision
    }

    pub fn trimmed(&self) -> u64 {
        self.trimmed
    }

    pub fn event(&self, id: EventId) -> Option<&Arc<TraceEvent>> {
        let at = self.positions.get(&id).copied()?;
        match self.items.get(at)? {
            TimelineItem::Row(row) => row.events().iter().find(|event| event.id == id),
            TimelineItem::Prompt(event)
            | TimelineItem::Text(event)
            | TimelineItem::Gate(event)
            | TimelineItem::Permission(event)
            | TimelineItem::Question(event)
            | TimelineItem::Error(event) => Some(event),
        }
    }

    pub fn apply(&mut self, event: Arc<TraceEvent>) -> Option<TimelineChange> {
        let output = event.kind == TraceKind::GateCheck
            || matches!(RowKind::of(&event), Some(RowKind::Edit | RowKind::Device));
        let change = self.place(event)?;
        if output {
            self.outputs_revision += 1;
        }
        Some(change)
    }

    fn place(&mut self, event: Arc<TraceEvent>) -> Option<TimelineChange> {
        if let Some(at) = self.positions.get(&event.id).copied() {
            self.items.get_mut(at)?.replace(event);
            return Some(TimelineChange::Changed { at });
        }
        let id = event.id;
        let item = TimelineItem::of(event)?;
        if let TimelineItem::Row(fresh) = &item
            && let Some(at) = self.latest_row_of(fresh.author())
            && let Some(TimelineItem::Row(open)) = self.items.get_mut(at)
            && open.kind().joins(fresh.kind())
            && open.events().len() < GROUP_LIMIT
        {
            open.push(fresh.kind(), Arc::clone(&fresh.events()[0]));
            self.positions.insert(id, at);
            return Some(TimelineChange::Changed { at });
        }
        let at = self.items.len();
        self.positions.insert(id, at);
        self.items.push(item);
        Some(TimelineChange::Added { at })
    }

    fn latest_row_of(&self, author: Option<EventId>) -> Option<usize> {
        self.items
            .iter()
            .enumerate()
            .rev()
            .map_while(|(at, item)| match item {
                TimelineItem::Row(row) => Some((at, row)),
                _ => None,
            })
            .find(|(_, row)| row.author() == author)
            .map(|(at, _)| at)
    }

    pub fn keep_last(&mut self, limit: usize) -> bool {
        let surplus = self.items.len().saturating_sub(limit);
        let before = self.items.len();
        let mut at = 0;
        self.items.retain(|item| {
            let kept = at >= surplus || item.awaits_user();
            at += 1;
            kept
        });
        let gone = before - self.items.len();
        if gone == 0 {
            return false;
        }
        self.trimmed += u64::try_from(gone).unwrap_or(u64::MAX);
        self.outputs_revision += 1;
        self.positions.clear();
        for (at, item) in self.items.iter().enumerate() {
            match item {
                TimelineItem::Row(row) => {
                    for event in row.events() {
                        self.positions.insert(event.id, at);
                    }
                }
                other => {
                    self.positions.insert(other.key(), at);
                }
            }
        }
        true
    }

    pub fn awaiting_user(&self) -> Option<&TimelineItem> {
        self.items.iter().rev().find(|item| item.awaits_user())
    }

    pub fn waiting_at_front(&self) -> usize {
        self.items
            .iter()
            .take_while(|item| item.awaits_user())
            .count()
    }

    pub fn rows(&self, kind: RowKind) -> impl Iterator<Item = &ToolRow> {
        self.items.iter().filter_map(move |item| match item {
            TimelineItem::Row(row) if row.kind() == kind => Some(row),
            _ => None,
        })
    }

    pub fn events_of(&self, kind: RowKind) -> impl Iterator<Item = &Arc<TraceEvent>> {
        self.items.iter().flat_map(move |item| match item {
            TimelineItem::Row(row) => row.events_of(kind).collect::<Vec<_>>(),
            _ => Vec::new(),
        })
    }

    pub fn file_changes(&self) -> Vec<FileChange> {
        let mut changes: Vec<FileChange> = Vec::new();
        for event in self.events_of(RowKind::Edit) {
            let TracePayload::FileEdit {
                path,
                added,
                removed,
                diff,
            } = &event.payload
            else {
                continue;
            };
            match changes.iter_mut().find(|change| change.path == *path) {
                Some(change) => {
                    change.added += added;
                    change.removed += removed;
                    change.hunks.push(diff.clone());
                }
                None => changes.push(FileChange {
                    path: path.clone(),
                    added: *added,
                    removed: *removed,
                    hunks: vec![diff.clone()],
                }),
            }
        }
        changes
    }
}
