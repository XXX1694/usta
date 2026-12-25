use std::fs;

use ade_ui::{ids, toasts};
use gpui_kit::component::input::RopeExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::repo::lines;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::click;
use crate::support::{frame, open, wait_until};

const HALF: &str = "line 27 and a half";

fn line_with(desk: &Desk, words: &str, cx: &mut VisualTestContext) -> (u32, usize) {
    let view = desk.view(cx).unwrap();
    let hunks = view.files[0].hunks.iter();
    let found = hunks.flat_map(|hunk| {
        let lines = hunk.lines.iter().enumerate();
        lines.map(|(at, line)| (hunk.old_start, at, line.text.clone()))
    });
    let mut found = found.filter(|(_, _, text)| text == words);
    let (hunk, at, _) = found.next().unwrap();
    (hunk, at)
}

fn begins(desk: &Desk, cx: &mut VisualTestContext) {
    let (hunk, at) = line_with(desk, HALF, cx);
    click(ids::diff_line(FILE, hunk, at), cx);
    click(ids::LINE_CHANGE, cx);
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::LINE_FIELD).visible()));
}

#[gpui_kit::test]
fn a_line_is_changed_where_it_is_read_and_can_be_undone(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    let file = desk.repo.root.join(FILE);
    let before = fs::read_to_string(&file).unwrap();
    begins(&desk, cx);
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("line 27 and more");
    cx.update(|window, cx| window.press("enter", cx));
    let wanted = before.replace(HALF, "line 27 and more");
    wait_until(cx, "the file to be written", |_| {
        fs::read_to_string(&file).unwrap() == wanted
    });
    wait_until(cx, "the way back", |cx| {
        !cx.update(|_, cx| toasts::shown(cx)).is_empty()
    });
    cx.update(|window, _| assert!(window.try_find(ids::COMMENT_BOX).is_none()));
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    cx.update(|window, cx| page.update(cx, |page, cx| page.sweeps_back(window, cx)));
    wait_until(cx, "the file as it was", |_| {
        fs::read_to_string(&file).unwrap() == before
    });
}

#[gpui_kit::test]
fn a_line_that_the_agent_changed_meanwhile_is_left(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    let file = desk.repo.root.join(FILE);
    let theirs = fs::read_to_string(&file).unwrap().replace(HALF, "theirs");
    begins(&desk, cx);
    cx.simulate_keystrokes("cmd-a");
    cx.simulate_input("mine");
    fs::write(&file, &theirs).unwrap();
    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the word about it", |cx| {
        !cx.update(|_, cx| toasts::shown(cx)).is_empty()
    });
    assert_eq!(fs::read_to_string(&file).unwrap(), theirs);
}

#[gpui_kit::test]
fn the_rest_of_a_long_change_is_read_in_the_code(cx: &mut TestAppContext) {
    const LONG: &str = "src/long.txt";
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.write(cx, LONG, &lines(1_200), 1);
    wait_until(cx, "the way to the rest", |cx| {
        cx.update(|window, _| window.try_find(ids::changed_rest(LONG)).is_some())
    });
    let session = desk.session;
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.edit_file_at(session, LONG, 501, cx);
    });
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    wait_until(cx, "the first line that was not shown", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().and_then(|front| front.read(cx).field());
            field.is_some_and(|field| {
                let field = field.read(cx);
                field.text().offset_to_point(field.cursor()).row == 500
            })
        })
    });
}
