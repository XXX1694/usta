use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use ade_core::timeline::target_of;
use ade_core::{PermissionDecision, RowKind, TimelineItem, TraceEvent, TracePayload};

use super::{Named, named, text_of};

fn turns_the_talk(asked: &TraceEvent) -> bool {
    match &asked.payload {
        TracePayload::Question { answer, .. } => answer.is_some(),
        TracePayload::Permission { decision, .. } => matches!(
            decision,
            Some(
                PermissionDecision::Deny
                    | PermissionDecision::Cancelled
                    | PermissionDecision::NotAsked
            )
        ),
        _ => false,
    }
}

pub(super) struct Turn<'a> {
    pub(super) asked: &'a str,
    pub(super) task: Option<String>,
    edited: Vec<&'a str>,
    pub(super) answered: Option<&'a str>,
    pub(super) was_turned: bool,
}

fn edited_by(item: &TimelineItem) -> Vec<&str> {
    match item {
        TimelineItem::Row(row) => {
            let edits = row.events_of(RowKind::Edit);
            edits
                .map(|edit| target_of(edit).unwrap_or_default())
                .collect()
        }
        TimelineItem::Subagent(subagent) => subagent.items().iter().flat_map(edited_by).collect(),
        _ => Vec::new(),
    }
}

pub(super) struct Work<'a> {
    pub(super) root: &'a Path,
    pub(super) opened: &'a Path,
}

fn plain(path: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                plain.pop();
            }
            other => plain.push(other),
        }
    }
    plain
}

impl Work<'_> {
    fn path_in_git(&self, edited: &str) -> Option<PathBuf> {
        let whole = plain(&self.opened.join(edited));
        let is_one_folder = self.opened.file_name() == self.root.file_name();
        let as_opened = || whole.strip_prefix(self.opened).ok();
        let under_git = whole.strip_prefix(self.root).ok();
        let inside = under_git.or_else(|| as_opened().filter(|_| is_one_folder));
        inside.map(Path::to_path_buf)
    }
}

pub(super) fn to_commit<'a>(
    mut turns: Vec<Turn<'a>>,
    changed: &[&str],
    work: &Work<'_>,
) -> Option<Turn<'a>> {
    let changed: HashSet<&Path> = changed.iter().map(|file| Path::new(*file)).collect();
    let is_in_it = |edited: &&str| {
        let path = work.path_in_git(edited);
        path.is_some_and(|path| changed.contains(path.as_path()))
    };
    let still_there = turns
        .iter()
        .position(|turn| turn.edited.iter().any(is_in_it));
    if let Some(at) = still_there {
        return Some(turns.swap_remove(at));
    }
    let worked = turns.iter().position(|turn| !turn.edited.is_empty());
    let at = worked.or(turns.len().checked_sub(1))?;
    let turn = turns.swap_remove(at);
    Some(Turn {
        answered: None,
        ..turn
    })
}

pub(super) fn turns_since(items: &[TimelineItem], committed: Option<i64>) -> Vec<Turn<'_>> {
    let mut turns = Vec::new();
    let mut said = None;
    let mut closed: Option<(Option<&str>, bool)> = None;
    let mut was_turned = false;
    let mut files = Vec::new();
    for item in items.iter().rev() {
        let prompt = match item {
            TimelineItem::Prompt(prompt) => prompt,
            TimelineItem::Text(answer) => {
                said = said.or(Some(text_of(answer)));
                continue;
            }
            TimelineItem::Permission(asked) | TimelineItem::Question(asked) => {
                if turns_the_talk(asked) {
                    said = None;
                    was_turned = true;
                }
                continue;
            }
            other => {
                let paths = edited_by(other);
                if !paths.is_empty() {
                    closed.get_or_insert((said, was_turned));
                    files.extend(paths);
                }
                continue;
            }
        };
        if committed.is_some_and(|committed| prompt.started_at.timestamp() <= committed) {
            break;
        }
        said = None;
        was_turned = false;
        let asked = text_of(prompt);
        let task = match named(asked) {
            Named::Task(task) => Some(task),
            Named::Withheld => None,
            Named::Nothing => continue,
        };
        let (answered, was_turned) = closed.take().unwrap_or_default();
        turns.push(Turn {
            asked,
            task,
            edited: std::mem::take(&mut files),
            answered,
            was_turned,
        });
    }
    turns.reverse();
    turns
}
