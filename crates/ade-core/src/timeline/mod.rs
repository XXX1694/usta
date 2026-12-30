mod item;
mod label;
mod outputs;
mod recovered;
mod row;
mod rows;
mod subagent;

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};

pub use item::TimelineItem;
pub(crate) use label::tense_of;
pub use label::{event_label, file_name, target_of};
pub(crate) use outputs::MOST_EDITS;
pub use outputs::{EditedFile, FileChange, diff_of};
pub use row::{RowKind, RowLabel, ToolRow};
pub use subagent::{Subagent, SubagentState};
pub(crate) use subagent::{failed_by_its_report, is_launch, was_denied};

use crate::ids::EventId;
use crate::server_call::ServerCall;
use crate::trace::{TraceEvent, TraceKind};
use outputs::Earlier;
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

#[derive(Clone, Debug, Default)]
pub struct Timeline {
    rows: Rows,
    steps: Vec<Arc<TraceEvent>>,
    earlier: Earlier,
    tells_its_calls: bool,
    outputs_revision: u64,
}

fn was_refused_by_you(event: &TraceEvent) -> bool {
    event.was_asked() && was_denied(event)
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

    pub fn trimmed(&self) -> u64 {
        self.rows.trimmed()
    }

    pub fn event(&self, id: EventId) -> Option<&Arc<TraceEvent>> {
        let step = || self.steps.iter().rev().find(|step| step.id == id);
        self.rows.event(id).or_else(step)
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
        self.rows.begins()
    }

    pub fn begins_at(&mut self, event: Option<EventId>) {
        self.rows.begins_at(event);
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
        told.earlier = std::mem::take(&mut self.earlier);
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
        let output = outputs::is_output(&event);
        let change = self.place(event)?;
        if output {
            self.outputs_revision += 1;
        }
        Some(change)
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
        if event.awaits_user() || was_refused_by_you(&event) {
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

    pub fn awaiting_user(&self) -> Option<&TimelineItem> {
        self.items().iter().rev().find(|item| item.awaits_user())
    }

    pub fn waits_for_you(&self, call: &TraceEvent) -> bool {
        let Some(told) = ServerCall::of(call).filter(|_| call.is_running()) else {
            return false;
        };
        let mut asked = self.items().iter().filter_map(|item| match item {
            TimelineItem::Permission(event) => Some(event),
            _ => None,
        });
        asked.any(|event| event.parent_id == call.parent_id && told.is_asked_about_in(event))
    }

    pub fn pinned_at_front(&self) -> usize {
        self.rows.kept_at_front()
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
}
