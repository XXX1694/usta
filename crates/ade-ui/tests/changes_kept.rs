#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::open;
use support::repo::lines;
use support::review::{FILE, desk};
use support::settings::{click, typed};

fn can_commit(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.find(ids::CHANGES_COMMIT).disabled() != Some(true))
}

#[gpui_kit::test]
fn a_commit_that_a_hook_refuses_keeps_its_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.write(cx, FILE, &lines(31), 1);
    desk.hook("pre-commit", "echo 'lint: 3 problems' >&2\nexit 1");
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);

    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);

    let (said, failed) = desk.note(cx).unwrap();
    assert!(failed);
    assert!(said.contains("lint: 3 problems"), "{said}");
    assert!(!said.contains("Reword the notes"), "{said}");
    assert!(can_commit(cx), "the message is still in the box");

    desk.hook("pre-commit", "exit 0");
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    assert_eq!(
        desk.repo.git(&["log", "-1", "--format=%s"]),
        "Reword the notes"
    );
    desk.write(cx, FILE, &lines(32), 1);
    assert!(!can_commit(cx), "the committed message left the box");
}

#[gpui_kit::test]
fn words_written_while_the_commit_runs_stay_in_the_box(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.write(cx, FILE, &lines(31), 1);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    cx.update(|window, cx| {
        window.click(ids::CHANGES_COMMIT, cx);
        window.click(ids::CHANGES_MESSAGE, cx);
        window.input(" and more", cx);
    });
    assert!(desk.busy(cx), "the commit has not finished yet");
    desk.wait_for_git(cx);

    assert_eq!(
        desk.repo.git(&["log", "-1", "--format=%s"]),
        "Reword the notes"
    );
    desk.write(cx, FILE, &lines(32), 1);
    assert!(can_commit(cx));
}

#[gpui_kit::test]
fn a_commit_that_ends_behind_another_session_settles_its_own_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let other = desk.start_another(cx);
    desk.open(desk.session, cx);
    desk.write(cx, FILE, &lines(31), 1);
    let commit_and_leave = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.click(ids::CHANGES_COMMIT, cx);
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.open_session(other, cx));
        });
        assert!(desk.busy(cx), "the commit has not finished yet");
        desk.wait_for_git(cx);
    };
    desk.hook("pre-commit", "exit 1");
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);

    commit_and_leave(cx);
    assert!(!can_commit(cx), "the other session has no message");
    desk.open(desk.session, cx);
    assert!(can_commit(cx), "the refused message came back");

    desk.hook("pre-commit", "exit 0");
    commit_and_leave(cx);
    assert_eq!(
        desk.repo.git(&["log", "-1", "--format=%s"]),
        "Reword the notes"
    );
    desk.open(desk.session, cx);
    desk.write(cx, FILE, &lines(32), 1);
    assert!(!can_commit(cx), "the committed message does not come back");
}
