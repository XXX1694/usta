#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::{ids, toasts};
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;

use support::agent::{permission, ready, settle, write};
use support::{agent_screen, frame, open, open_session, use_fake_agent, wait_until};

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
    for _ in 0..15 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        frame(cx);
    }

    let screen = agent_screen(&shell, id, cx);
    assert!(screen.contains("run the build"), "{screen}");
    assert!(!screen.contains("^M"), "{screen}");
    cx.update(|_, cx| assert_eq!(toasts::shown(cx).len(), 1));
}
