use std::collections::HashMap;
use std::sync::Arc;

use super::TimelineChange;
use super::item::TimelineItem;
use super::row::ToolRow;
use crate::ids::EventId;
use crate::trace::TraceEvent;

const GROUP_LIMIT: usize = 50;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Rows {
    items: Vec<TimelineItem>,
    positions: HashMap<EventId, usize>,
    trimmed: u64,
    kept: usize,
    begins: Option<Arc<TraceEvent>>,
}

impl Rows {
    pub(super) fn items(&self) -> &[TimelineItem] {
        &self.items
    }

    pub(super) fn trimmed(&self) -> u64 {
        self.trimmed
    }

    pub(super) fn replace(&mut self, gone: &Rows) {
        let rows = u64::try_from(gone.items.len()).unwrap_or(u64::MAX);
        self.trimmed += gone.trimmed.saturating_add(rows);
        self.begins.clone_from(&gone.begins);
    }

    pub(super) fn event(&self, id: EventId) -> Option<&Arc<TraceEvent>> {
        self.items.get(self.position(id)?)?.event(id)
    }

    pub(super) fn position(&self, id: EventId) -> Option<usize> {
        self.positions.get(&id).copied()
    }

    pub(super) fn item_mut(&mut self, at: usize) -> Option<&mut TimelineItem> {
        self.items.get_mut(at)
    }

    pub(super) fn items_mut(&mut self) -> impl Iterator<Item = &mut TimelineItem> {
        self.items.iter_mut()
    }

    pub(super) fn learn(&mut self, id: EventId, at: usize) {
        self.positions.insert(id, at);
    }

    pub(super) fn add(&mut self, id: EventId, item: TimelineItem) -> usize {
        let at = self.items.len();
        self.positions.insert(id, at);
        self.items.push(item);
        at
    }

    pub(super) fn take(&mut self, id: EventId) -> Option<usize> {
        let at = self.position(id)?;
        let alone = self.items.get(at).is_some_and(|item| item.key() == id);
        if !alone {
            return None;
        }
        self.items.remove(at);
        self.positions = self.found();
        Some(at)
    }

    fn found(&self) -> HashMap<EventId, usize> {
        self.items
            .iter()
            .enumerate()
            .flat_map(|(at, item)| item.event_ids().into_iter().map(move |id| (id, at)))
            .collect()
    }

    pub(super) fn place(&mut self, event: Arc<TraceEvent>) -> Option<TimelineChange> {
        if let Some(at) = self.position(event.id) {
            self.items.get_mut(at)?.replace(event);
            return Some(TimelineChange::Changed { at });
        }
        let id = event.id;
        let item = TimelineItem::of(event)?;
        if let TimelineItem::Row(fresh) = &item
            && let Some((at, open)) = self.latest_row()
            && open.kind().joins(fresh.kind())
            && open.events().len() < GROUP_LIMIT
        {
            open.push(fresh.kind(), Arc::clone(&fresh.events()[0]));
            self.positions.insert(id, at);
            return Some(TimelineChange::Changed { at });
        }
        let at = self.add(id, item);
        Some(TimelineChange::Added { at })
    }

    fn latest_row(&mut self) -> Option<(usize, &mut ToolRow)> {
        self.items
            .iter_mut()
            .enumerate()
            .rev()
            .find(|(_, item)| !item.is_subagent())
            .and_then(|(at, item)| match item {
                TimelineItem::Row(row) => Some((at, row)),
                _ => None,
            })
    }

    pub(super) fn held(&self) -> usize {
        self.positions.len()
    }

    pub(super) fn begins(&self) -> Option<&Arc<TraceEvent>> {
        let first = || {
            let mut loose = self.items.iter().filter(|item| !item.is_pinned());
            loose.find_map(TimelineItem::first_event)
        };
        self.begins.as_ref().or_else(first)
    }

    pub(super) fn begins_at(&mut self, event: Option<EventId>) {
        self.begins = event.and_then(|id| self.event(id)).cloned();
    }

    pub(super) fn kept_at_front(&self) -> usize {
        let begins = self.begins.as_ref();
        let tail = begins.and_then(|event| self.position(event.id));
        tail.unwrap_or_else(|| {
            let pinned = self.items.iter().take_while(|item| item.is_pinned());
            pinned.count()
        })
    }

    pub(super) fn holds_more_than(&self, events: usize) -> bool {
        let held = self.held();
        held > events && held > self.kept + events / 4 && self.loose() > events
    }

    fn loose(&self) -> usize {
        let loose = self.items.iter().filter(|item| !item.is_pinned());
        loose.map(TimelineItem::weight).sum()
    }

    pub(super) fn keep_events(&mut self, limit: usize) -> bool {
        let is_cut = self.keep(limit, TimelineItem::weight);
        if !is_cut {
            self.positions = self.found();
        }
        self.kept = self.held();
        is_cut
    }

    pub(super) fn keep_last(&mut self, limit: usize) -> bool {
        self.keep(limit, |_| 1)
    }

    fn keep(&mut self, limit: usize, weight: impl Fn(&TimelineItem) -> usize) -> bool {
        let before = self.items.len();
        let (mut held, mut from) = (0, before);
        let loose = self.items.iter().enumerate().rev();
        for (at, item) in loose.filter(|(_, item)| !item.is_pinned()) {
            held += weight(item);
            if held > limit && from < before {
                break;
            }
            from = at;
        }
        if from == 0 {
            return false;
        }
        let begins = self.items.get(from).and_then(TimelineItem::first_event);
        let begins = begins.cloned();
        let asked = self.items.iter().rposition(TimelineItem::is_prompt);
        let mut at = 0;
        self.items.retain(|item| {
            let stays = at >= from || item.is_pinned() || Some(at) == asked;
            at += 1;
            stays
        });
        let gone = before - self.items.len();
        if gone == 0 {
            return false;
        }
        self.trimmed += u64::try_from(gone).unwrap_or(u64::MAX);
        self.positions = self.found();
        self.begins = begins;
        true
    }
}
