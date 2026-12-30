use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{SessionId, time};
use ade_git::{
    ChangeKind, Commit, CommitDetail, DiffLine, FileDiff, History, Hunk, LineKind, Log, NameKind,
    View,
};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, TestSupportExt, Window, div};

use super::arriving::Arriving;
use super::grove::grove;
use super::live::{Agent, places};
use super::look::{Lanes, Look};
use super::makers::Makers;
use super::row::{Row, row};
use super::sample::Sample;
use super::server::Server;
use super::shape::Shape;

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

pub(crate) fn project_at_work() -> Log {
    let now = time::now().timestamp();
    let mut story = Sample::by("Dana Ospan");
    let start = story.commit("Start the project", now - 40 * DAY, &[]);
    let screen = story.commit("feat: the first screen", now - 9 * DAY, &[start]);
    story.written_by("Timur Akhmet");
    let count = story.commit("fix(totals): count every item", now - 5 * DAY, &[screen]);
    story.written_by("Dana Ospan");
    let words = story.commit("docs: say what this is", now - 4 * DAY, &[screen]);
    let test = story.commit("test(totals): an empty list", now - 3 * DAY, &[count]);
    let merged = story.commit("merge: the totals", now - 2 * DAY, &[words, test]);
    let money = story.commit("feat: other currencies", now - 20 * HOUR, &[merged]);
    let enter = story.commit(
        "feat(login): a field for the name",
        now - 3 * HOUR,
        &[money],
    );
    let theirs = story.commit("fix: a price without cents", now - 2 * HOUR, &[money]);
    let guide = story.commit("docs: how to run it", now - 50 * MINUTE, &[money]);
    let dark = story.commit("feat(theme): a dark page", now - 35 * MINUTE, &[guide]);
    let check = story.commit("test(login): a wrong password", now - 9 * MINUTE, &[enter]);
    story.name(NameKind::Tag, "v1.0", merged);
    story.worktree("usta/login", check, "/work/slot-1");
    story.worktree("usta/dark-page", dark, "/work/slot-2");
    story.here("main", guide, "/work/harbor_app");
    story.on_the_server("main", theirs);
    story.log()
}

const BEFORE: &str = "total = sum(prices)";
const AFTER: &str = "total = sum(price * count for price, count in items)";

fn line(kind: LineKind, text: &str) -> DiffLine {
    let removed = kind == LineKind::Removed;
    DiffLine {
        kind,
        old_line: removed.then_some(12),
        new_line: (!removed).then_some(12),
        text: text.to_owned(),
        missing_newline: false,
    }
}

pub(super) fn told_in_the_demo(commit: &Commit) -> CommitDetail {
    let hunk = Hunk {
        old_start: 12,
        old_len: 1,
        new_start: 12,
        new_len: 1,
        section: None,
        lines: vec![
            line(LineKind::Removed, BEFORE),
            line(LineKind::Added, AFTER),
        ],
    };
    CommitDetail {
        id: commit.id,
        parents: commit.parents.to_vec(),
        subject: commit.subject.to_string(),
        body: String::new(),
        author: commit.author.to_string(),
        email: String::new(),
        at: commit.at(),
        files: vec![FileDiff {
            path: "src/totals.py".to_owned(),
            old_path: None,
            kind: ChangeKind::Modified,
            staged: false,
            added: 1,
            removed: 1,
            binary: false,
            too_large: false,
            not_here: false,
            stamp: None,
            hunks: vec![hunk],
        }],
        left_out: 0,
    }
}

fn made_by_agents(history: &History) -> Makers {
    let agent = SessionId::new();
    let is_theirs = |commit: &&Arc<Commit>| {
        let kinds = ["feat(login)", "test(login)", "feat(theme)"];
        kinds.iter().any(|kind| commit.subject.starts_with(kind))
    };
    let commits = history.commits().iter().filter(is_theirs);
    commits.map(|commit| (commit.id, agent)).collect()
}

pub(crate) fn still(log: &Log, view: &View, width: Pixels, opened: usize) -> AnyElement {
    let history = log.seen(view, None);
    let agents: Vec<Agent> = view
        .at_work
        .iter()
        .map(|folder| Agent {
            folder: folder.clone(),
            busy: true,
        })
        .collect();
    let look = Rc::new(Look {
        room: width,
        chosen: Some(opened),
        lanes: Lanes::fit(history.width(), width),
        shape: Arc::new(Shape::of(&history)),
        places: Arc::new(places(&history, &agents, &made_by_agents(&history))),
        here: history.head().and_then(|head| history.place_of(head)),
        open: view.open.clone(),
        pointed: None,
        server: Server::GITHUB,
        history: Arc::new(history),
    });
    let drawn = Rc::clone(&look);
    let build = move |seen: Range<usize>, window: &mut Window, cx: &mut App| {
        let mut rows = Vec::new();
        for at in seen {
            let Some(commit) = drawn.history.commit(at) else {
                continue;
            };
            let told = Row {
                commit,
                at,
                chosen: at == opened,
                lit: false,
                ink: 1.0,
                names_ink: 1.0,
            };
            let row = row(&drawn, &told, window, cx);
            rows.push(row.test_support().into_any_element());
        }
        rows
    };
    div()
        .w(width)
        .child(grove(look, Arriving::NOTHING, build))
        .into_any_element()
}
