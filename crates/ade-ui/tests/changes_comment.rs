#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, ScrollDelta, TestAppContext, point, px};

use support::pointer::{bounds, click_on, shared_spot};
use support::review::{FILE, desk};
use support::settings::{click, typed};
use support::{frame, open};

#[gpui_kit::test]
fn a_comment_on_a_line_lands_in_the_message_box_and_is_not_sent(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = desk.edit(cx);
    let hunk = &view.files[0].hunks[1];
    let at = hunk
        .lines
        .iter()
        .position(|line| line.text.contains("and a half"))
        .unwrap();
    let line = hunk.lines[at].new_line.unwrap();

    click(ids::diff_line(FILE, hunk.old_start, at), cx);
    cx.update(|window, _| {
        assert!(window.find(ids::COMMENT_BOX).visible());
        assert_eq!(window.find(ids::COMMENT_SEND).disabled(), Some(true));
    });
    typed(ids::COMMENT_INPUT, "say why this is here", cx);
    click(ids::COMMENT_SEND, cx);

    let written = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(written, format!("@{FILE}:{line} say why this is here"));
    cx.update(|window, _| assert!(window.try_find(ids::COMMENT_BOX).is_none()));
    desk.cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(desk.session).unwrap();
        assert!(session.prompt.is_empty());
    });

    click(ids::diff_line(FILE, hunk.old_start, at), cx);
    typed(ids::COMMENT_INPUT, "and one more", cx);
    cx.update(|window, cx| window.press("enter", cx));
    frame(cx);
    let written = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(
        written,
        format!("@{FILE}:{line} say why this is here\n@{FILE}:{line} and one more")
    );
}

#[gpui_kit::test]
fn a_click_on_the_pinned_head_does_not_reach_the_line_under_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let more = (0..60).map(|at| format!("more {at}\n")).collect::<String>();
    desk.write(cx, FILE, &more, 1);
    let view = desk.view(cx).unwrap();
    let (hunk, count) = (
        view.files[0].hunks[0].old_start,
        view.files[0].hunks[0].lines.len(),
    );
    cx.update(|window, cx| {
        let down = ScrollDelta::Pixels(point(px(0.), px(-120.)));
        window.scroll(ids::CHANGES_SCROLL, down, cx);
    });
    frame(cx);
    let head = bounds(cx, ids::CHANGES_PINNED).unwrap();
    let covered =
        (0..count).find_map(|at| shared_spot(head, bounds(cx, ids::diff_line(FILE, hunk, at))?));
    click_on(cx, covered.expect("a line under the pinned head"));
    assert!(bounds(cx, ids::COMMENT_BOX).is_none());

    let seen = (0..count).find_map(|at| {
        let line: Bounds<_> = bounds(cx, ids::diff_line(FILE, hunk, at))?;
        (line.top() > head.bottom()).then(|| line.center())
    });
    click_on(cx, seen.unwrap());
    assert!(bounds(cx, ids::COMMENT_BOX).is_some());
}
