use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::rows::Rows;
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

#[derive(Clone, Debug)]
pub struct EditedFile<'a> {
    pub path: &'a str,
    pub added: u32,
    pub removed: u32,
    pub edits: Vec<&'a Arc<TraceEvent>>,
}

pub fn diff_of(edit: &TraceEvent) -> Option<&str> {
    match &edit.payload {
        TracePayload::FileEdit { diff, .. } => Some(diff),
        _ => None,
    }
}

fn path_of(edit: &TraceEvent) -> Option<String> {
    match &edit.payload {
        TracePayload::FileEdit { path, .. } => Some(path.clone()),
        _ => None,
    }
}

impl<'a> EditedFile<'a> {
    fn new(path: &'a str) -> Self {
        Self {
            path,
            added: 0,
            removed: 0,
            edits: Vec::new(),
        }
    }

    pub fn diffs(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.edits.iter().filter_map(|edit| diff_of(edit))
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Earlier {
    steps: Vec<Arc<TraceEvent>>,
    outputs: Vec<Arc<TraceEvent>>,
    files_let_go: HashSet<String>,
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

    pub fn remember_outputs(&mut self, earlier: Vec<Arc<TraceEvent>>) {
        self.earlier.files_let_go.clear();
        self.keep_outputs(earlier);
    }

    fn keep_outputs(&mut self, mut earlier: Vec<Arc<TraceEvent>>) {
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

    pub fn held(&self) -> usize {
        self.rows.held()
    }

    pub fn holds_more_than(&self, events: usize) -> bool {
        self.rows.holds_more_than(events)
    }

    pub fn keep_last(&mut self, rows: usize) -> bool {
        self.cut(|told| told.keep_last(rows))
    }

    pub fn keep_events(&mut self, events: usize) -> bool {
        self.cut(|told| told.keep_events(events))
    }

    pub fn forget_what_was_before(&mut self) {
        let earlier = std::mem::take(&mut self.earlier);
        let mut files = earlier.files_let_go;
        files.extend(earlier.outputs.iter().filter_map(|event| path_of(event)));
        self.earlier.files_let_go = files;
        self.outputs_revision += 1;
    }

    pub fn edited_count(&self) -> usize {
        let files = self.edited_files();
        let mut paths: HashSet<&str> = files.iter().map(|file| file.path).collect();
        paths.extend(self.earlier.files_let_go.iter().map(String::as_str));
        paths.len()
    }

    fn cut(&mut self, cuts: impl FnOnce(&mut Rows) -> bool) -> bool {
        let told = self.events().filter(|event| is_output(event));
        let earlier = self.earlier.outputs.iter();
        let earlier = earlier.filter(|event| !self.is_told(event.id));
        let outputs: Vec<_> = earlier.chain(told).cloned().collect();
        let trimmed = cuts(&mut self.rows);
        if trimmed {
            self.keep_outputs(outputs);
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

    pub fn edited_files(&self) -> Vec<EditedFile<'_>> {
        let mut edits: Vec<_> = self.earlier_outputs(TraceKind::FileEdit).collect();
        edits.extend(self.events_of(RowKind::Edit));
        edits.sort_by_key(|event| event.started_at);
        let mut places: HashMap<&str, usize> = HashMap::new();
        let mut files: Vec<EditedFile<'_>> = Vec::new();
        for event in edits {
            let TracePayload::FileEdit {
                path,
                added,
                removed,
                ..
            } = &event.payload
            else {
                continue;
            };
            let place = *places.entry(path).or_insert(files.len());
            if place == files.len() {
                files.push(EditedFile::new(path));
            }
            if let Some(file) = files.get_mut(place) {
                file.added += added;
                file.removed += removed;
                file.edits.push(event);
            }
        }
        files
    }

    pub fn file_changes(&self) -> Vec<FileChange> {
        let files = self.edited_files().into_iter();
        files
            .map(|file| FileChange {
                path: file.path.to_owned(),
                added: file.added,
                removed: file.removed,
                hunks: file.diffs().map(str::to_owned).collect(),
            })
            .collect()
    }
}
