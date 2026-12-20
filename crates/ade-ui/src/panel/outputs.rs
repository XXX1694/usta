use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{
    RowKind, SessionId, TaskSession, Timeline, TimelineItem, ToolRow, TraceEvent, TracePayload,
};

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
    pub fn refresh(&mut self, session: &TaskSession, timeline: Option<&Timeline>) {
        let revision = timeline.map(Timeline::outputs_revision).unwrap_or_default();
        let key = (session.id, revision);
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        self.files = Rc::new(
            timeline
                .map(|timeline| files(timeline, &session.project_root))
                .unwrap_or_default(),
        );
        self.steps = Rc::new(timeline.map(steps).unwrap_or_default());
        self.checks = Rc::new(timeline.map(checks).unwrap_or_default());
    }
}

fn files(timeline: &Timeline, project_root: &Path) -> Vec<FileView> {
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
                path: display_path(&change.path, project_root),
                added: change.added,
                removed: change.removed,
                lines: clip(lines, layout::DIFF_LINES),
            }
        })
        .collect()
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::display_path;

    #[test]
    fn file_inside_project_is_shown_relative_to_it() {
        let root = Path::new("/Users/dev/app");
        assert_eq!(
            display_path("/Users/dev/app/src/main.rs", root),
            "src/main.rs"
        );
    }

    #[test]
    fn file_outside_project_keeps_its_path() {
        let root = Path::new("/Users/dev/app");
        assert_eq!(
            display_path("/Users/dev/other/main.rs", root),
            "/Users/dev/other/main.rs"
        );
    }

    #[test]
    fn sibling_with_shared_name_prefix_keeps_its_path() {
        let root = Path::new("/Users/dev/app");
        assert_eq!(
            display_path("/Users/dev/app2/main.rs", root),
            "/Users/dev/app2/main.rs"
        );
    }

    #[test]
    fn relative_path_is_kept_as_it_is() {
        let root = Path::new("/Users/dev/app");
        assert_eq!(display_path("src/lib.rs", root), "src/lib.rs");
    }

    #[test]
    fn project_root_itself_keeps_its_path() {
        let root = Path::new("/Users/dev/app");
        assert_eq!(display_path("/Users/dev/app", root), "/Users/dev/app");
    }
}
