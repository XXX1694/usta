#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use support::agent::written;
use support::keys::{bind, has_focus, press};
use support::pointer::bounds;
use support::review::{FILE, desk};
use support::{frame, open};

const OTHER: &str = "src/other.txt";

fn into_the_diff(cx: &mut VisualTestContext) {
    press(cx, "cmd-l");
    for _ in 0..30 {
        if has_focus(cx, ids::DIFF_KEYS) {
            frame(cx);
            return;
        }
        press(cx, "tab");
    }
    panic!("Tab never reached the changes");
}

fn marked(cx: &mut VisualTestContext, path: &str) -> bool {
    cx.update(|window, _| window.find(ids::viewed(path)).checked() == Some(true))
}

#[gpui_kit::test]
fn a_line_is_commented_from_the_keyboard(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let desk = desk(&shell, cx);
    let view = desk.edit(cx);
    let hunk = &view.files[0].hunks[0];
    into_the_diff(cx);
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert!(bounds(cx, ids::COMMENT_BOX).is_some());
    let line = &hunk.lines[1];
    let number = line.new_line.or(line.old_line).unwrap();

    cx.update(|window, cx| window.input("not this one", cx));
    press(cx, "escape");
    assert!(bounds(cx, ids::COMMENT_BOX).is_none());
    assert!(has_focus(cx, ids::DIFF_KEYS), "back on the line");

    press(cx, "enter");
    cx.update(|window, cx| window.input("why", cx));
    press(cx, "enter");
    assert_eq!(written(&shell, cx), format!("@{FILE}:{number} why"));
}

#[gpui_kit::test]
fn the_head_of_a_file_marks_it_viewed_and_opens_it_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    desk.write(cx, OTHER, "one\n", 1);
    into_the_diff(cx);
    press(cx, "enter");
    assert!(marked(cx, FILE));
    press(cx, "down");
    press(cx, "enter");
    assert!(marked(cx, OTHER), "a file put aside has no lines to walk");
    press(cx, "up");
    press(cx, "right");
    assert!(!marked(cx, FILE));
    press(cx, "down");
    press(cx, "left");
    press(cx, "enter");
    assert!(marked(cx, FILE), "left goes from a line to its file");
    press(cx, "escape");
    cx.update(|window, cx| window.input("hello", cx));
    assert_eq!(written(&shell, cx), "hello");
}

#[gpui_kit::test]
fn the_line_the_keyboard_is_on_stays_in_sight(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let desk = desk(&shell, cx);
    let long = (0..90).map(|at| format!("more {at}\n")).collect::<String>();
    let view = desk.write(cx, FILE, &long, 1);
    cx.simulate_resize(size(px(1440.), px(700.)));
    let hunk = &view.files[0].hunks[0];
    into_the_diff(cx);
    press(cx, "end");
    frame(cx);
    frame(cx);
    let last = ids::diff_line(FILE, hunk.old_start, hunk.lines.len() - 1);
    let page = bounds(cx, ids::CHANGES_SCROLL).unwrap();
    let line = bounds(cx, last).unwrap();
    assert!(line.top() >= page.top() && line.bottom() <= page.bottom());
    for _ in 0..40 {
        press(cx, "up");
    }
    frame(cx);
    frame(cx);
    let line = ids::diff_line(FILE, hunk.old_start, hunk.lines.len() - 41);
    let line = bounds(cx, line).unwrap();
    let head = bounds(cx, ids::CHANGES_PINNED).unwrap();
    assert!(
        line.top() >= head.bottom() && line.bottom() <= page.bottom(),
        "{line:?} between {head:?} and {page:?}"
    );
}

#[gpui_kit::test]
fn only_the_file_the_keyboard_is_in_has_more_stops(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    desk.write(cx, OTHER, "one\n", 1);
    into_the_diff(cx);
    let mut met = Vec::new();
    for _ in 0..12 {
        press(cx, "tab");
        for path in [FILE, OTHER] {
            if has_focus(cx, ids::viewed(path)) {
                met.push(path);
            }
        }
    }
    assert_eq!(met, [FILE]);
}
