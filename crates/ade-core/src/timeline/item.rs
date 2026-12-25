use std::sync::Arc;

use super::row::{RowKind, ToolRow};
use super::subagent::Subagent;
use crate::ids::EventId;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

#[derive(Clone, Debug, PartialEq)]
pub enum TimelineItem {
    Prompt(Arc<TraceEvent>),
    Text(Arc<TraceEvent>),
    Row(ToolRow),
    Subagent(Arc<Subagent>),
    Gate(Arc<TraceEvent>),
    Permission(Arc<TraceEvent>),
    Question(Arc<TraceEvent>),
    Error(Arc<TraceEvent>),
    Drawing(Arc<TraceEvent>),
}

impl TimelineItem {
    pub(super) fn of(event: Arc<TraceEvent>) -> Option<Self> {
        match event.kind {
            TraceKind::Prompt => Some(TimelineItem::Prompt(event)),
            TraceKind::Message => Some(TimelineItem::Text(event)),
            TraceKind::GateCheck => Some(TimelineItem::Gate(event)),
            TraceKind::Permission => Some(TimelineItem::Permission(event)),
            TraceKind::Question => Some(TimelineItem::Question(event)),
            TraceKind::Error => Some(TimelineItem::Error(event)),
            TraceKind::Drawing if matches!(event.payload, TracePayload::Drawing { .. }) => {
                Some(TimelineItem::Drawing(event))
            }
            _ => RowKind::of(&event).map(|kind| TimelineItem::Row(ToolRow::new(kind, event))),
        }
    }

    pub fn key(&self) -> EventId {
        match self {
            TimelineItem::Row(row) => row.key(),
            TimelineItem::Subagent(subagent) => subagent.key(),
            TimelineItem::Prompt(event)
            | TimelineItem::Text(event)
            | TimelineItem::Gate(event)
            | TimelineItem::Permission(event)
            | TimelineItem::Question(event)
            | TimelineItem::Error(event)
            | TimelineItem::Drawing(event) => event.id,
        }
    }

    pub fn is_prompt(&self) -> bool {
        matches!(self, TimelineItem::Prompt(_))
    }

    pub fn is_subagent(&self) -> bool {
        matches!(self, TimelineItem::Subagent(_))
    }

    pub fn awaits_user(&self) -> bool {
        match self {
            TimelineItem::Permission(event) | TimelineItem::Question(event) => event.awaits_user(),
            _ => false,
        }
    }

    pub(super) fn is_pinned(&self) -> bool {
        match self {
            TimelineItem::Subagent(subagent) => subagent.is_open(),
            other => other.awaits_user(),
        }
    }

    pub(super) fn event(&self, id: EventId) -> Option<&Arc<TraceEvent>> {
        match self {
            TimelineItem::Row(row) => row.events().iter().find(|event| event.id == id),
            TimelineItem::Subagent(subagent) => subagent.event(id),
            TimelineItem::Prompt(event)
            | TimelineItem::Text(event)
            | TimelineItem::Gate(event)
            | TimelineItem::Permission(event)
            | TimelineItem::Question(event)
            | TimelineItem::Error(event)
            | TimelineItem::Drawing(event) => Some(event),
        }
    }

    pub(super) fn first_event(&self) -> Option<&Arc<TraceEvent>> {
        match self {
            TimelineItem::Row(row) => row.events().first(),
            TimelineItem::Subagent(subagent) => subagent.first_event(),
            other => other.event(other.key()),
        }
    }

    pub(super) fn weight(&self) -> usize {
        match self {
            TimelineItem::Row(row) => row.events().len(),
            TimelineItem::Subagent(subagent) => subagent.weight(),
            _ => 1,
        }
    }

    pub(super) fn event_ids(&self) -> Vec<EventId> {
        match self {
            TimelineItem::Row(row) => row.events().iter().map(|event| event.id).collect(),
            TimelineItem::Subagent(subagent) => subagent.event_ids(),
            other => vec![other.key()],
        }
    }

    pub(super) fn events_of(&self, kind: RowKind) -> Vec<&Arc<TraceEvent>> {
        match self {
            TimelineItem::Row(row) => row.events_of(kind).collect(),
            TimelineItem::Subagent(subagent) => subagent.events_of(kind),
            _ => Vec::new(),
        }
    }

    pub(super) fn replace(&mut self, event: Arc<TraceEvent>) {
        match self {
            TimelineItem::Row(row) => row.replace(event),
            TimelineItem::Subagent(subagent) => Arc::make_mut(subagent).hear(event),
            TimelineItem::Prompt(known)
            | TimelineItem::Text(known)
            | TimelineItem::Gate(known)
            | TimelineItem::Permission(known)
            | TimelineItem::Question(known)
            | TimelineItem::Error(known)
            | TimelineItem::Drawing(known) => *known = event,
        }
    }
}
