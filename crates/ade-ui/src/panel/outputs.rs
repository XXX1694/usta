use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{RowKind, SessionId, Timeline, TimelineItem, ToolRow, TraceEvent, TracePayload};

use crate::detail::{DetailLine, clip, diff_lines};
use crate::theme::layout;

pub(super) struct FileView {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    pub lines: Vec<DetailLine>,
}

#[derive(Default)]
pub(super) struct Outputs {
    key: Option<(SessionId, u64)>,
    pub files: Rc<Vec<FileView>>,
    pub steps: Rc<Vec<Arc<TraceEvent>>>,
    pub checks: Rc<Vec<Arc<TraceEvent>>>,
}

impl Outputs {
    pub fn refresh(&mut self, session: SessionId, timeline: Option<&Timeline>) {
        let revision = timeline.map(Timeline::outputs_revision).unwrap_or_default();
        if self.key == Some((session, revision)) {
            return;
        }
        self.key = Some((session, revision));
        self.files = Rc::new(timeline.map(files).unwrap_or_default());
        self.steps = Rc::new(timeline.map(steps).unwrap_or_default());
        self.checks = Rc::new(timeline.map(checks).unwrap_or_default());
    }
}

fn files(timeline: &Timeline) -> Vec<FileView> {
    timeline
        .file_changes()
        .into_iter()
        .map(|change| {
            let lines = change
                .hunks
                .iter()
                .flat_map(|hunk| diff_lines(hunk))
                .collect();
            FileView {
                path: change.path,
                added: change.added,
                removed: change.removed,
                lines: clip(lines, layout::DIFF_LINES),
            }
        })
        .collect()
}

fn steps(timeline: &Timeline) -> Vec<Arc<TraceEvent>> {
    timeline
        .rows(RowKind::Device)
        .flat_map(ToolRow::events)
        .cloned()
        .collect()
}

fn checks(timeline: &Timeline) -> Vec<Arc<TraceEvent>> {
    let mut named = HashSet::new();
    let mut latest: Vec<Arc<TraceEvent>> = timeline
        .items()
        .iter()
        .rev()
        .filter_map(|item| match item {
            TimelineItem::Gate(event) => Some(event),
            _ => None,
        })
        .filter(|event| match &event.payload {
            TracePayload::Gate { check, .. } => named.insert(check.clone()),
            _ => false,
        })
        .cloned()
        .collect();
    latest.reverse();
    latest
}
