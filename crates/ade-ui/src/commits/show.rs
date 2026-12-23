use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{SessionId, time};
use ade_git::{History, NameKind};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, TestSupportExt, Window, div};

use super::grove::grove;
use super::look::{Lanes, Look, live_lines};
use super::row::{Row, row};
use super::sample::Sample;
use super::shape::Shape;

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

pub(crate) fn project_at_work() -> History {
    let now = time::now().timestamp();
    let mut story = Sample::by("Dana Ospan");
    let start = story.commit("Start the shop", now - 40 * DAY, &[]);
    let items = story.commit("feat: the first items", now - 9 * DAY, &[start]);
    story.written_by("Timur Akhmet");
    let count = story.commit("fix(cart): count every item", now - 5 * DAY, &[items]);
    story.written_by("Dana Ospan");
    let words = story.commit("docs: say what this is", now - 4 * DAY, &[items]);
    let test = story.commit("test(cart): an empty cart", now - 3 * DAY, &[count]);
    let merged = story.commit("merge: the totals", now - 2 * DAY, &[words, test]);
    let pots = story.commit("feat: sell teapots", now - 20 * HOUR, &[merged]);
    let enter = story.commit("feat(login): a field for the name", now - 3 * HOUR, &[pots]);
    let theirs = story.commit("feat: sell trays", now - 2 * HOUR, &[pots]);
    let tea = story.commit("docs: tell about the tea", now - 50 * MINUTE, &[pots]);
    let dark = story.commit("feat(theme): a dark page", now - 35 * MINUTE, &[tea]);
    let check = story.commit("test(login): a wrong password", now - 9 * MINUTE, &[enter]);
    story.name(NameKind::Tag, "v1.0", merged);
    story.name(NameKind::Server, "origin/main", theirs);
    story.worktree("usta/login", check, "/work/slot-1");
    story.worktree("usta/dark-page", dark, "/work/slot-2");
    story.here("main", tea, Some(theirs));
    story.told(None)
}

pub(crate) fn still(history: History, width: Pixels, opened: usize) -> AnyElement {
    let tips: Vec<usize> = (0..history.len())
        .filter(|at| history.names(*at).iter().any(|name| name.folder.is_some()))
        .collect();
    let maker = SessionId::new();
    let by_agents = tips.iter().filter_map(|at| history.commit(*at));
    let makers = by_agents.map(|commit| (commit.id, maker)).collect();
    let lanes = Lanes::fit(history.width(), width);
    let look = Rc::new(Look {
        room: width,
        makers: Arc::new(makers),
        lanes,
        shape: Arc::new(Shape::of(&history)),
        live: Arc::new(live_lines(&history, &tips)),
        here: history.head().and_then(|head| history.place_of(head)),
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
            };
            let row = row(&drawn, &told, window, cx);
            rows.push(row.test_support().into_any_element());
        }
        rows
    };
    div()
        .w(width)
        .child(grove(look, (0, Pixels::ZERO), build))
        .into_any_element()
}
