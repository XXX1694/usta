mod item;
mod label;
mod row;
mod rows;
mod subagent;

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};

pub use item::TimelineItem;
pub use label::{event_label, file_name, target_of};
pub use row::{RowKind, RowLabel, ToolRow};
pub use subagent::{Subagent, SubagentState};
pub(crate) use subagent::{failed_by_its_report, is_launch};

use crate::ids::EventId;
use crate::trace::{TraceEvent, TraceKind, TracePayload};
use rows::Rows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineChange {
    Added {
        at: usize,
    },
    Changed {
        at: usize,
    },
    Moved {
        item: EventId,
        from: usize,
        to: usize,
    },
}

impl TimelineChange {
    pub fn at(self) -> usize {
        match self {
            TimelineChange::Added { at }
            | TimelineChange::Changed { at }
            | TimelineChange::Moved { to: at, .. } => at,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FileChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    pub hunks: Vec<String>,
}

const MOST_STEPS: usize = 200;

#[derive(Clone, Debug, Default)]
pub struct Timeline {
    rows: Rows,
    steps: Vec<Arc<TraceEvent>>,
    earlier_steps: Vec<Arc<TraceEvent>>,
    tells_its_calls: bool,
    outputs_revision: u64,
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
        self.rows.items()
    }

    pub fn len(&self) -> usize {
        self.items().len()
    }

    pub fn is_empty(&self) -> bool {
        self.items().is_empty()
    }

    pub fn outputs_revision(&self) -> u64 {
        self.outputs_revision
    }

    pub fn trimmed(&self) -> u64 {
        self.rows.trimmed()
    }

    pub fn event(&self, id: EventId) -> Option<&Arc<TraceEvent>> {
        let step = || self.steps.iter().rev().find(|step| step.id == id);
        self.rows.event(id).or_else(step)
    }

    pub fn device_steps(&self) -> impl Iterator<Item = &Arc<TraceEvent>> {
        let known = |step: &&Arc<TraceEvent>| !self.steps.iter().any(|known| known.id == step.id);
        let left = MOST_STEPS.saturating_sub(self.steps.len());
        let surplus = self.earlier_steps.len().saturating_sub(left);
        let earlier = self.earlier_steps.iter().skip(surplus);
        earlier.filter(known).chain(&self.steps)
    }

    pub fn remember_steps(&mut self, earlier: Vec<Arc<TraceEvent>>) {
        self.earlier_steps = earlier;
        self.outputs_revision += 1;
    }

    pub fn row_of(&self, event: EventId) -> Option<usize> {
        self.rows.position(event)
    }

    pub fn told_events(&self) -> impl Iterator<Item = &Arc<TraceEvent>> {
        self.events().chain(&self.steps)
    }

    fn events(&self) -> impl Iterator<Item = &Arc<TraceEvent>> {
        self.items().iter().flat_map(|item| {
            let ids = item.event_ids().into_iter();
            ids.filter_map(|id| item.event(id))
        })
    }

    pub fn begins_with(&self) -> Option<&Arc<TraceEvent>> {
        let first = self.items().iter().find(|item| !item.is_pinned())?;
        first.event(first.key())
    }

    fn starts_at(&self) -> Option<DateTime<Utc>> {
        self.begins_with().map(|event| event.started_at)
    }

    pub fn lacks(&self, stored: &TraceEvent) -> bool {
        match self.event(stored.id) {
            Some(known) => !known.is_settled() && stored.is_settled(),
            None if self.trimmed() == 0 => true,
            None => self
                .starts_at()
                .is_none_or(|start| stored.started_at >= start),
        }
    }

    pub fn retell(&mut self, stored: impl IntoIterator<Item = TraceEvent>) {
        let place = |event: &TraceEvent| (event.started_at, event.id);
        let mut events: BTreeMap<_, Arc<TraceEvent>> = stored
            .into_iter()
            .map(|event| (place(&event), Arc::new(event)))
            .collect();
        for known in self.told_events() {
            let stored = events.get(&place(known));
            if stored.is_none_or(|stored| known.is_settled() || !stored.is_settled()) {
                events.insert(place(known), Arc::clone(known));
            }
        }
        let mut told = Self::from_events(events.into_values());
        told.outputs_revision += self.outputs_revision + 1;
        told.earlier_steps = std::mem::take(&mut self.earlier_steps);
        told.rows.replace(&self.rows);
        *self = told;
    }

    pub fn apply(&mut self, event: Arc<TraceEvent>) -> Option<TimelineChange> {
        let kind = RowKind::of(&event);
        if kind == Some(RowKind::Device) {
            if event.kind == TraceKind::DeviceAction {
                self.step(&event);
                if self.tells_its_calls {
                    return None;
                }
            } else {
                self.tells_its_calls = true;
            }
        }
        let output = event.kind == TraceKind::GateCheck || kind == Some(RowKind::Edit);
        let change = self.place(event)?;
        if output {
            self.outputs_revision += 1;
        }
        Some(change)
    }

    fn step(&mut self, event: &Arc<TraceEvent>) {
        match self.steps.iter_mut().find(|known| known.id == event.id) {
            Some(known) => *known = Arc::clone(event),
            None => self.steps.push(Arc::clone(event)),
        }
        if self.steps.len() > MOST_STEPS {
            self.steps.remove(0);
        }
        self.outputs_revision += 1;
    }

    fn place(&mut self, event: Arc<TraceEvent>) -> Option<TimelineChange> {
        if is_launch(&event) {
            return Some(self.launched(event));
        }
        let Some(author) = event.parent_id else {
            return self.rows.place(event);
        };
        if event.was_asked()
            && let Some((_, subagent)) = self.subagent(author)
        {
            subagent.asked(&event);
        }
        if event.awaits_user() {
            return self.rows.place(event);
        }
        TimelineItem::of(Arc::clone(&event))?;
        let id = event.id;
        let left = self.rows.take(id);
        let change = match self.subagent(author) {
            Some((at, subagent)) => {
                subagent.hear(event);
                TimelineChange::Changed { at }
            }
            None => {
                let subagent = Subagent::unannounced(author, event);
                let item = TimelineItem::Subagent(Arc::new(subagent));
                let at = self.rows.add(author, item);
                TimelineChange::Added { at }
            }
        };
        let to = change.at();
        self.rows.learn(id, to);
        Some(match left {
            Some(from) => TimelineChange::Moved { item: id, from, to },
            None => change,
        })
    }

    fn launched(&mut self, event: Arc<TraceEvent>) -> TimelineChange {
        if let Some((_, outer)) = event.parent_id.and_then(|outer| self.subagent(outer)) {
            outer.hear(Arc::clone(&event));
        }
        let id = event.id;
        if let Some((at, subagent)) = self.subagent(id) {
            subagent.hear(event);
            if let Some(ended) = subagent.ended_at() {
                let kind = subagent.kind().to_owned();
                self.end_unannounced(&kind, ended);
            }
            return TimelineChange::Changed { at };
        }
        let item = TimelineItem::Subagent(Arc::new(Subagent::launched(event)));
        TimelineChange::Added {
            at: self.rows.add(id, item),
        }
    }

    fn subagent(&mut self, key: EventId) -> Option<(usize, &mut Subagent)> {
        let at = self.rows.position(key)?;
        match self.rows.item_mut(at)? {
            TimelineItem::Subagent(subagent) if subagent.key() == key => {
                Some((at, Arc::make_mut(subagent)))
            }
            _ => None,
        }
    }

    fn open_subagents(&mut self) -> impl Iterator<Item = &mut Arc<Subagent>> {
        self.rows.items_mut().filter_map(|item| match item {
            TimelineItem::Subagent(subagent) if subagent.is_open() => Some(subagent),
            _ => None,
        })
    }

    fn end_unannounced(&mut self, kind: &str, at: DateTime<Utc>) {
        let awaited = self
            .open_subagents()
            .any(|subagent| subagent.kind() == kind && subagent.holds_the_turn());
        if awaited {
            return;
        }
        for subagent in self.open_subagents() {
            if subagent.kind() == kind && subagent.is_unannounced() {
                Arc::make_mut(subagent).end_with_its_launch(at);
            }
        }
    }

    pub fn subagents_left(&mut self) -> bool {
        let gone = self
            .open_subagents()
            .map(|subagent| Arc::make_mut(subagent).leave())
            .filter(|left| *left)
            .count();
        gone > 0
    }

    pub fn keep_last(&mut self, limit: usize) -> bool {
        let trimmed = self.rows.keep_last(limit);
        if trimmed {
            self.outputs_revision += 1;
        }
        trimmed
    }

    pub fn awaiting_user(&self) -> Option<&TimelineItem> {
        self.items().iter().rev().find(|item| item.awaits_user())
    }

    pub fn pinned_at_front(&self) -> usize {
        self.items()
            .iter()
            .take_while(|item| item.is_pinned())
            .count()
    }

    pub fn events_of(&self, kind: RowKind) -> impl Iterator<Item = &Arc<TraceEvent>> {
        let mut found: Vec<&Arc<TraceEvent>> = self
            .items()
            .iter()
            .flat_map(|item| item.events_of(kind))
            .collect();
        found.sort_by_key(|event| event.started_at);
        found.into_iter()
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
