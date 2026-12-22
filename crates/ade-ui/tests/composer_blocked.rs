#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::AgentStatus;
use ade_ui::{ids, toasts};
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;

use support::agent::{permission, ready, settle, status, write, written};
use support::keys::press;
use support::{agent_screen, open, use_fake_agent};

#[gpui_kit::test]
fn a_command_that_cannot_go_stays_in_the_message_box(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::NeedsYou, cx);
    permission(&shell, id, cx);

    for command in ["/compact", "/effort", "/clear"] {
        write(cx, command, "enter");
        assert_eq!(written(&shell, cx), command);
        cx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert!(window.try_find(ids::EFFORT_PANEL).is_none());
        });
        assert!(!agent_screen(&shell, id, cx).contains(command));
        press(cx, "cmd-a");
        press(cx, "backspace");
    }
}

#[gpui_kit::test]
fn a_conversation_that_was_not_cleared_says_so(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    write(cx, "/clear", "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    permission(&shell, id, cx);

    cx.update(|window, cx| window.click(ids::QUESTION_ANSWER, cx));
    settle(cx);

    assert!(!agent_screen(&shell, id, cx).contains("/clear"));
    cx.update(|_, cx| assert_eq!(toasts::shown(cx).len(), 1));
}
