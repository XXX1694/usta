use ade_ui::{ids, toasts};
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;

use crate::support::agent::{permission, ready, settle, write, written};
use crate::support::{agent_screen, frame, open, open_session, use_fake_agent, wait_until};

#[gpui_kit::test]
fn clear_goes_to_the_session_whose_dialog_was_open(cx: &mut TestAppContext) {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, first.path(), cx);
    let (_, asked) = ready(&shell, first.path(), cx);
    let (_, other) = ready(&shell, second.path(), cx);
    open_session(&shell, cx, asked);
    write(cx, "/clear", "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));

    open_session(&shell, cx, other);
    cx.update(|window, cx| window.press("enter", cx));
    settle(cx);

    wait_until(cx, "the command to reach an agent", |cx| {
        agent_screen(&shell, asked, cx).contains("/clear")
            || agent_screen(&shell, other, cx).contains("/clear")
    });
    assert!(agent_screen(&shell, asked, cx).contains("/clear"));
    assert!(!agent_screen(&shell, other, cx).contains("/clear"));
    frame(cx);
}

#[gpui_kit::test]
fn enter_is_not_typed_into_a_card_that_opened_after_the_paste(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("run the build", cx);
        window.press("enter", cx);
    });
    frame(cx);
    permission(&shell, id, cx);
    settle(cx);
    wait_until(cx, "the paste to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("run the build")
    });
    for _ in 0..15 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        frame(cx);
    }

    let screen = agent_screen(&shell, id, cx);
    assert!(!screen.contains("^M"), "{screen}");
    cx.update(|_, cx| assert_eq!(toasts::shown(cx).len(), 1));
}

#[gpui_kit::test]
fn typing_goes_back_to_the_composer_after_the_effort_slider(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    open_session(&shell, cx, id);
    for close in ["enter", "escape"] {
        write(cx, "/effort", "enter");
        cx.update(|window, _| assert!(window.try_find(ids::EFFORT_PANEL).is_some()));
        cx.update(|window, cx| window.press(close, cx));
        settle(cx);
        cx.update(|window, cx| window.input("x", cx));
        frame(cx);
        assert_eq!(written(&shell, cx), "x", "after {close}");
        cx.update(|window, cx| window.press("backspace", cx));
        frame(cx);
    }
}

#[gpui_kit::test]
fn the_effort_command_does_not_take_the_keyboard_while_a_card_is_open(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    permission(&shell, id, cx);
    write(cx, "/effort", "enter");
    cx.update(|window, cx| {
        assert!(window.try_find(ids::EFFORT_PANEL).is_none());
        window.input("x", cx);
    });
    frame(cx);
    assert_eq!(
        written(&shell, cx),
        "/effortx",
        "the command that could not go is still there, and typing goes on in the box"
    );
}
