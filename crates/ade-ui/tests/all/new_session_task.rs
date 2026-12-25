use ade_core::SessionId;
use ade_ui::{Shell, ids, new_session};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::keys::press;
use crate::support::settings::click;
use crate::support::yard::desk;
use crate::support::{cockpit, frame, open, use_fake_agent, wait_until};

const TASK: &str = "Count the cart twice";

fn queued(shell: &Entity<Shell>, session: SessionId, cx: &mut VisualTestContext) -> Vec<String> {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).queued(session))
}

fn shown(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<SessionId> {
    cockpit(shell, cx).read_with(cx, |cockpit, _| cockpit.shown_session())
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.has_active_dialog(cx))
}

#[gpui_kit::test]
fn a_new_session_begins_with_its_task(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    frame(cx);
    cx.update(|window, cx| window.input(TASK, cx));
    frame(cx);
    press(cx, "shift-enter");
    cx.update(|window, cx| window.input("and show the sum", cx));
    frame(cx);
    assert!(is_open(cx), "⇧Enter makes a new line");
    press(cx, "enter");

    assert!(!is_open(cx), "Enter starts");
    let session = shown(&shell, cx).unwrap();
    assert_eq!(
        queued(&shell, session, cx),
        [format!("{TASK}\nand show the sum")],
        "it goes when Claude Code is ready"
    );
}

#[gpui_kit::test]
fn an_empty_field_starts_an_empty_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    frame(cx);
    press(cx, "enter");
    let session = shown(&shell, cx).unwrap();
    assert!(queued(&shell, session, cx).is_empty());
}

#[gpui_kit::test]
fn a_task_goes_with_its_session_into_a_new_worktree(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    wait_until(cx, "the project to be known as a repository", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::NEW_SESSION_PLACE).is_some())
    });
    cx.update(|window, cx| window.input(TASK, cx));
    cx.update(|window, cx| {
        window.within(ids::NEW_SESSION_PLACE_TABS).click(1usize, cx);
    });
    frame(cx);
    click(ids::NEW_SESSION_START, cx);
    let (session, _) = desk.started(None, cx);
    frame(cx);
    assert_eq!(queued(&shell, session, cx), [TASK]);
}

#[gpui_kit::test]
fn what_was_written_is_still_there_when_the_form_was_left(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let view = desk.cockpit.clone();
    let opens = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
        frame(cx);
    };
    opens(cx);
    cx.update(|window, cx| window.input(TASK, cx));
    frame(cx);
    press(cx, "escape");
    assert!(!is_open(cx));
    opens(cx);
    press(cx, "enter");
    let session = shown(&shell, cx).unwrap();
    assert_eq!(queued(&shell, session, cx), [TASK]);
    opens(cx);
    press(cx, "enter");
    let next = shown(&shell, cx).unwrap();
    assert_ne!(next, session);
    assert!(queued(&shell, next, cx).is_empty(), "a task is given once");
}
