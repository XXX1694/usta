use std::collections::{BTreeMap, HashMap};

use ade_core::timeline::FileChange;
use ade_core::{EventId, TaskSession, Timeline, TimelineItem, TracePayload, time};
use ade_git::{ChangeKind, DiffLine, FileDiff, FileStatus, Hunk, LineKind, Snapshot};

pub(super) use ade_git::Made;

use crate::cockpit::{GitView, pretended};

const BASE: &str = "main";
const HEAD: &str = "3f9c2ab";
const HUNK: &str = "@@ ";
const NEW_FILE: &str = "@@ -0,0 ";
const TESTS: &str = "test/";

pub(super) fn view_of(session: &TaskSession, timeline: Option<&Timeline>) -> GitView {
    let mut files: Vec<FileDiff> = timeline
        .map(Timeline::file_changes)
        .unwrap_or_default()
        .iter()
        .map(file)
        .collect();
    files.sort_by(|one, other| one.path.cmp(&other.path));
    GitView {
        snapshot: Snapshot {
            root: session.project_root.clone(),
            branch: session.branch.clone(),
            head: Some(HEAD.to_owned()),
            committed_at: None,
            elsewhere: ade_git::Elsewhere::default(),
            upstream: None,
            ahead: 0,
            behind: 0,
            files: files.iter().map(status).collect(),
        },
        files,
        base: Some(BASE.to_owned()),
        unmerged: 0,
        is_counted: true,
        remote: true,
        server: Some("GitHub"),
        repo: None,
        under_way: None,
        merging: None,
        made: Vec::new(),
        earlier: Vec::new(),
    }
}

pub(super) fn edits_of_each_request(timeline: &Timeline) -> HashMap<EventId, Vec<FileDiff>> {
    let mut asked: Vec<_> = timeline
        .items()
        .iter()
        .filter_map(|item| match item {
            TimelineItem::Prompt(event) => Some((event.started_at, event.id)),
            _ => None,
        })
        .collect();
    asked.sort();
    let mut edits: HashMap<EventId, BTreeMap<String, FileChange>> = asked
        .iter()
        .map(|(_, request)| (*request, BTreeMap::new()))
        .collect();
    for event in timeline.told_events() {
        let TracePayload::FileEdit {
            path,
            added,
            removed,
            diff,
        } = &event.payload
        else {
            continue;
        };
        let of = asked.iter().rev().find(|(at, _)| *at <= event.started_at);
        let Some(files) = of.and_then(|(_, request)| edits.get_mut(request)) else {
            continue;
        };
        let change = files.entry(path.clone()).or_insert_with(|| FileChange {
            path: path.clone(),
            added: 0,
            removed: 0,
            hunks: Vec::new(),
        });
        change.added += added;
        change.removed += removed;
        change.hunks.push(diff.clone());
    }
    edits
        .into_iter()
        .map(|(request, files)| (request, files.values().map(file).collect()))
        .collect()
}

pub(super) fn made_of(message: &str, view: &GitView) -> Made {
    let (stat, files) = (view.stat(), view.files.iter());
    Made {
        id: pretended(),
        at: time::now().timestamp(),
        subject: message.to_owned(),
        paths: files.map(|file| file.path.clone()).collect(),
        files: stat.files,
        added: stat.added,
        removed: stat.removed,
    }
}

pub(super) fn after_the_commit(session: &TaskSession, made: Made) -> GitView {
    let view = view_of(session, None);
    GitView {
        remote: false,
        snapshot: Snapshot {
            head: Some(made.id.short()),
            ..view.snapshot
        },
        made: vec![made],
        ..view
    }
}

pub(super) fn on_the_road(session: &TaskSession, made: &Made, is_sent: bool) -> GitView {
    let view = after_the_commit(session, made.clone());
    let branch = session.branch.as_ref().filter(|_| is_sent);
    GitView {
        remote: true,
        unmerged: 1,
        is_counted: true,
        snapshot: Snapshot {
            upstream: branch.map(|branch| format!("origin/{branch}")),
            head: Some(made.id.to_string()),
            ..view.snapshot
        },
        ..view
    }
}

fn status(file: &FileDiff) -> FileStatus {
    let kind = Some(file.kind);
    FileStatus {
        path: file.path.clone(),
        old_path: None,
        staged: kind.filter(|_| file.staged),
        unstaged: kind.filter(|_| !file.staged),
    }
}

fn file(change: &FileChange) -> FileDiff {
    let new = change
        .hunks
        .first()
        .is_some_and(|diff| diff.starts_with(NEW_FILE));
    let staged = change.path.starts_with(TESTS);
    let mut hunks: Vec<Hunk> = change.hunks.iter().flat_map(|diff| hunks(diff)).collect();
    hunks.sort_by_key(|hunk| hunk.new_start);
    FileDiff {
        path: change.path.clone(),
        old_path: None,
        kind: match (new, staged) {
            (true, true) => ChangeKind::Added,
            (true, false) => ChangeKind::Untracked,
            (false, _) => ChangeKind::Modified,
        },
        staged,
        added: change.added,
        removed: change.removed,
        binary: false,
        too_large: false,
        not_here: false,
        stamp: None,
        hunks,
    }
}

fn hunks(diff: &str) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = Vec::new();
    for line in diff.lines() {
        if line.starts_with(HUNK) {
            hunks.push(opened(line));
        } else if let Some(hunk) = hunks.last_mut() {
            take(hunk, line);
        }
    }
    hunks
}

fn opened(header: &str) -> Hunk {
    let mut parts = header.splitn(4, ' ').skip(1);
    let mut start = |sign: char| {
        parts
            .next()
            .and_then(|span| span.strip_prefix(sign)?.split(',').next()?.parse().ok())
            .unwrap_or(1)
    };
    let (old_start, new_start) = (start('-'), start('+'));
    let section = parts
        .next()
        .and_then(|rest| rest.strip_prefix("@@"))
        .map(str::trim)
        .filter(|section| !section.is_empty());
    Hunk {
        old_start,
        old_len: 0,
        new_start,
        new_len: 0,
        section: section.map(str::to_owned),
        lines: Vec::new(),
    }
}

fn take(hunk: &mut Hunk, line: &str) {
    let (kind, text) = match line.split_at_checked(1) {
        Some(("+", text)) => (LineKind::Added, text),
        Some(("-", text)) => (LineKind::Removed, text),
        Some((_, text)) => (LineKind::Context, text),
        None => (LineKind::Context, line),
    };
    let old = (kind != LineKind::Added).then(|| {
        hunk.old_len += 1;
        hunk.old_start + hunk.old_len - 1
    });
    let new = (kind != LineKind::Removed).then(|| {
        hunk.new_len += 1;
        hunk.new_start + hunk.new_len - 1
    });
    hunk.lines.push(DiffLine {
        kind,
        old_line: old,
        new_line: new,
        text: text.to_owned(),
        missing_newline: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIFF: &str = "@@ -4,3 +4,4 @@ class Trip {\n   one\n-  two\n+  three\n+  four\n   five\n@@ -40 +41 @@\n-last\n+end";

    #[test]
    fn a_diff_of_the_feed_reads_like_one_of_git() {
        let hunks = hunks(DIFF);
        assert_eq!(hunks.len(), 2);
        assert_eq!(hunks[0].header(), "@@ -4,3 +4,4 @@");
        assert_eq!(hunks[0].section.as_deref(), Some("class Trip {"));
        assert_eq!((hunks[1].old_start, hunks[1].new_start), (40, 41));
        assert_eq!(hunks[1].section, None);
        let numbers: Vec<_> = hunks[0]
            .lines
            .iter()
            .map(|line| (line.old_line, line.new_line))
            .collect();
        assert_eq!(
            numbers,
            [
                (Some(4), Some(4)),
                (Some(5), None),
                (None, Some(5)),
                (None, Some(6)),
                (Some(6), Some(7)),
            ]
        );
        assert_eq!(hunks[0].lines[0].text, "  one");
    }
}
