use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::timeline::{EditedFile, diff_of};
use ade_core::{SessionId, TaskSession, Timeline, TraceEvent, TracePayload};

use crate::detail::{DetailLine, first_lines};
use crate::theme::layout;

type Key = (SessionId, u64);
type Files = Rc<Vec<Rc<FileView>>>;

pub(super) struct FileView {
    pub path: String,
    pub added: u32,
    pub removed: u32,
    edits: Vec<Arc<TraceEvent>>,
    lines: OnceCell<Vec<DetailLine>>,
}

impl FileView {
    fn of(file: &EditedFile<'_>, project_root: &Path) -> Self {
        Self {
            path: display_path(file.path, project_root),
            added: file.added,
            removed: file.removed,
            edits: file.edits.iter().map(|edit| Arc::clone(edit)).collect(),
            lines: OnceCell::new(),
        }
    }

    fn is_still(&self, file: &EditedFile<'_>) -> bool {
        let same = |(known, now): (&Arc<TraceEvent>, &&Arc<TraceEvent>)| {
            Arc::ptr_eq(known, now) || known.payload == now.payload
        };
        self.edits.len() == file.edits.len() && self.edits.iter().zip(&file.edits).all(same)
    }

    fn diffs(&self) -> impl Iterator<Item = &str> {
        self.edits.iter().filter_map(|edit| diff_of(edit))
    }

    pub fn lines(&self) -> &[DetailLine] {
        self.lines
            .get_or_init(|| first_lines(self.diffs(), layout::DIFF_LINES))
    }

    pub fn weight(&self) -> (u32, u32, usize, usize) {
        let bytes = self.diffs().map(str::len).sum();
        (self.added, self.removed, self.edits.len(), bytes)
    }
}

#[derive(Clone, Default)]
pub(super) struct Told {
    pub steps: Rc<Vec<Arc<TraceEvent>>>,
    pub checks: Rc<Vec<Arc<TraceEvent>>>,
}

#[derive(Default)]
pub(super) struct Outputs {
    told: Option<(Key, Told)>,
    count: Option<(Key, usize)>,
    files: Option<(Key, Files)>,
}

fn key(session: &TaskSession, timeline: Option<&Timeline>) -> Key {
    let revision = timeline.map(Timeline::outputs_revision);
    (session.id, revision.unwrap_or_default())
}

fn known<T: Clone>(slot: &Option<(Key, T)>, key: Key) -> Option<T> {
    let (of, value) = slot.as_ref()?;
    (*of == key).then(|| value.clone())
}

impl Outputs {
    pub fn told(&mut self, session: &TaskSession, timeline: Option<&Timeline>) -> Told {
        let key = key(session, timeline);
        let told = known(&self.told, key).unwrap_or_else(|| Told {
            steps: Rc::new(timeline.map(steps).unwrap_or_default()),
            checks: Rc::new(timeline.map(checks).unwrap_or_default()),
        });
        self.told = Some((key, told.clone()));
        told
    }

    pub fn count(&mut self, session: &TaskSession, timeline: Option<&Timeline>) -> usize {
        let key = key(session, timeline);
        let count = known(&self.count, key)
            .unwrap_or_else(|| timeline.map_or(0, |timeline| timeline.edited_files().len()));
        self.count = Some((key, count));
        count
    }

    pub fn files(&mut self, session: &TaskSession, timeline: Option<&Timeline>) -> Files {
        let key = key(session, timeline);
        if let Some(files) = known(&self.files, key) {
            return files;
        }
        let before = self.files.take().filter(|((of, _), _)| *of == session.id);
        let before = before.map(|(_, files)| files).unwrap_or_default();
        let kept: HashMap<&str, &Rc<FileView>> = before
            .iter()
            .map(|file| (file.path.as_str(), file))
            .collect();
        let root = &session.project_root;
        let read = |file: &EditedFile<'_>| {
            let known = kept.get(display_path(file.path, root).as_str());
            match known.filter(|known| known.is_still(file)) {
                Some(known) => Rc::clone(known),
                None => Rc::new(FileView::of(file, root)),
            }
        };
        let edited = timeline.map(Timeline::edited_files).unwrap_or_default();
        let files: Files = Rc::new(edited.iter().map(read).collect());
        self.files = Some((key, Rc::clone(&files)));
        files
    }
}

fn display_path(path: &str, project_root: &Path) -> String {
    Path::new(path)
        .strip_prefix(project_root)
        .ok()
        .filter(|relative| !relative.as_os_str().is_empty())
        .map_or_else(
            || path.to_owned(),
            |relative| relative.to_string_lossy().into_owned(),
        )
}

fn steps(timeline: &Timeline) -> Vec<Arc<TraceEvent>> {
    timeline.device_steps().cloned().collect()
}

fn checks(timeline: &Timeline) -> Vec<Arc<TraceEvent>> {
    let mut named = HashSet::new();
    let mut latest: Vec<Arc<TraceEvent>> = timeline
        .checks()
        .rev()
        .filter(|event| match &event.payload {
            TracePayload::Gate { check, .. } => named.insert(check.clone()),
            _ => false,
        })
        .cloned()
        .collect();
    latest.reverse();
    latest
}

#[cfg(test)]
mod tests;
