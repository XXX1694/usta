use std::time::Duration;

use crate::support::history::wait_for_commits;
use crate::support::open;
use crate::support::review::{Desk, desk};
use crate::support::settings::{click, typed};
use crate::support::wakeups::{UNTIL_IT_STANDS, let_the_toolkit_rest, live_for, pass};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, Pixels, TestAppContext, VisualTestContext};

const COMES: Duration = Duration::from_millis(520);
const RESTS: Duration = Duration::from_millis(1_900);

fn says(cx: &mut VisualTestContext) -> (String, Bounds<Pixels>) {
    cx.update(|window, _| {
        let button = window.find(ids::CHANGES_COMMIT);
        (button.label().unwrap().to_owned(), button.bounds())
    })
}

fn is_there(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::CHANGES_COMMIT).is_some())
}

fn is_noted(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::CHANGES_NOTE).is_some())
}

fn commits(desk: &Desk, cx: &mut VisualTestContext) {
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    assert_eq!(says(cx).0, "Commit");
    click(ids::CHANGES_COMMIT, cx);
}

#[gpui_kit::test]
fn the_button_becomes_its_own_answer_on_the_same_place(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    let place = says(cx).1;
    commits(&desk, cx);
    assert_eq!(says(cx), ("Committing".to_owned(), place));
    desk.wait_for_git(cx);
    live_for(COMES, cx);
    assert_eq!(says(cx), ("Committed".to_owned(), place));
    assert!(!is_noted(cx), "nothing says it a second time");
    live_for(RESTS, cx);
    assert!(!is_there(cx), "nothing is left to commit");
    assert!(!is_noted(cx), "and nothing comes after it");
    wait_for_commits(&shell, 3, cx);
    pass(UNTIL_IT_STANDS, cx);
    let_the_toolkit_rest(cx);
    assert_eq!(pass(30, cx), 0, "a button at rest asks for no frames");
}

#[gpui_kit::test]
fn a_failure_gives_the_word_back_and_says_what_went_wrong(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.hook("pre-commit", "echo no; exit 1");
    commits(&desk, cx);
    assert_eq!(says(cx).0, "Committing");
    desk.wait_for_git(cx);
    live_for(COMES, cx);
    assert_eq!(says(cx).0, "Commit");
    assert!(is_noted(cx));
    cx.update(|window, _| {
        let button = window.find(ids::CHANGES_COMMIT);
        assert_ne!(button.disabled(), Some(true), "it can be tried again");
    });
}

#[gpui_kit::test]
fn what_the_word_does_not_say_is_still_told(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    desk.repo.write("src/extra.txt", "one\n");
    desk.wait_for(cx, "both files", |view| view.files.len() == 2);
    typed(ids::CHANGES_MESSAGE, "Two files", cx);
    desk.repo.write("src/extra.txt", "one and more\n");
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    live_for(COMES, cx);
    assert_ne!(says(cx).0, "Committed", "a part is not the whole");
    assert!(desk.said(cx).contains("without"), "{}", desk.said(cx));
    assert!(is_noted(cx));
}

#[gpui_kit::test]
fn with_reduce_motion_the_words_change_and_nothing_moves(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let desk = desk(&shell, cx);
    desk.edit(cx);
    let place = says(cx).1;
    commits(&desk, cx);
    desk.wait_for_git(cx);
    live_for(COMES, cx);
    assert_eq!(says(cx), ("Committed".to_owned(), place));
    let_the_toolkit_rest(cx);
    assert_eq!(pass(6, cx), 0, "nothing asks for a frame");
    live_for(RESTS, cx);
    assert!(!is_there(cx), "nothing is left to commit");
}
