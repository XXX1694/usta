#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_core::AgentStatus;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::agent::{ready, settle, status, write};
use support::{agent_screen, frame, open, use_fake_agent, wait_until};

fn drain(cx: &mut VisualTestContext) {
    for _ in 0..15 {
        std::thread::sleep(Duration::from_millis(20));
        frame(cx);
    }
}

#[gpui_kit::test]
fn a_queue_waits_while_the_session_needs_the_person(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "then add tests", "enter");

    status(&shell, id, AgentStatus::NeedsYou, cx);
    settle(cx);
    drain(cx);
    assert!(!agent_screen(&shell, id, cx).contains("then add tests"));
    cx.update(|window, _| assert!(window.try_find(ids::QUEUE_SEND).is_some()));

    status(&shell, id, AgentStatus::ReadyForReview, cx);
    settle(cx);
    wait_until(cx, "the queued message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("then add tests")
    });
}
