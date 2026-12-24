use std::sync::Arc;

use super::{RowKind, Timeline, TimelineItem};
use crate::ids::EventId;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

const MOST_STEPS: usize = 200;
const MOST_OUTPUTS: usize = 2_200;
pub(crate) const MOST_EDITS: usize = 2_000;

#[derive(Clone, Debug, PartialEq)]
pub struct FileChange {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    pub hunks: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Earlier {
    steps: Vec<Arc<TraceEvent>>,
    outputs: Vec<Arc<TraceEvent>>,
}

pub(super) fn is_output(event: &TraceEvent) -> bool {
    matches!(event.kind, TraceKind::GateCheck | TraceKind::FileEdit)
}

impl Timeline {
    pub fn outputs_revision(&self) -> u64 {
        self.outputs_revision
    }

    pub fn device_steps(&self) -> impl Iterator<Item = &Arc<TraceEvent>> {
        let known = |step: &&Arc<TraceEvent>| !self.steps.iter().any(|known| known.id == step.id);
        let left = MOST_STEPS.saturating_sub(self.steps.len());
        let surplus = self.earlier.steps.len().saturating_sub(left);
        let earlier = self.earlier.steps.iter().skip(surplus);
        earlier.filter(known).chain(&self.steps)
    }

    pub fn remember_steps(&mut self, earlier: Vec<Arc<TraceEvent>>) {
        self.earlier.steps = earlier;
        self.outputs_revision += 1;
    }

    pub fn remember_outputs(&mut self, mut earlier: Vec<Arc<TraceEvent>>) {
        earlier.sort_by_key(|event| (event.started_at, event.id));
        let surplus = earlier.len().saturating_sub(MOST_OUTPUTS);
        earlier.drain(..surplus);
        self.earlier.outputs = earlier;
        self.outputs_revision += 1;
    }

    pub(super) fn step(&mut self, event: &Arc<TraceEvent>) {
        match self.steps.iter_mut().find(|known| known.id == event.id) {
            Some(known) => *known = Arc::clone(event),
            None => self.steps.push(Arc::clone(event)),
        }
        if self.steps.len() > MOST_STEPS {
            self.steps.remove(0);
        }
        self.outputs_revision += 1;
    }

    fn is_told(&self, event: EventId) -> bool {
        self.rows.event(event).is_some()
    }

    fn earlier_outputs(&self, kind: TraceKind) -> impl Iterator<Item = &Arc<TraceEvent>> {
        let earlier = self.earlier.outputs.iter();
        earlier.filter(move |event| event.kind == kind && !self.is_told(event.id))
    }

    pub fn keep_last(&mut self, limit: usize) -> bool {
        let told = self.events().filter(|event| is_output(event));
        let earlier = self.earlier.outputs.iter();
        let earlier = earlier.filter(|event| !self.is_told(event.id));
        let outputs: Vec<_> = earlier.chain(told).cloned().collect();
        let trimmed = self.rows.keep_last(limit);
        if trimmed {
            self.remember_outputs(outputs);
        }
        trimmed
    }

    pub fn checks(&self) -> impl DoubleEndedIterator<Item = &Arc<TraceEvent>> {
        let here = self.items().iter().filter_map(|item| match item {
            TimelineItem::Gate(event) => Some(event),
            _ => None,
        });
        let earlier: Vec<_> = self.earlier_outputs(TraceKind::GateCheck).collect();
        earlier.into_iter().chain(here)
    }

    pub fn file_changes(&self) -> Vec<FileChange> {
        let mut edits: Vec<_> = self.earlier_outputs(TraceKind::FileEdit).collect();
        edits.extend(self.events_of(RowKind::Edit));
        edits.sort_by_key(|event| event.started_at);
        let mut changes: Vec<FileChange> = Vec::new();
        for event in edits {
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
