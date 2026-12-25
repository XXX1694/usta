use std::time::Duration;

use ade_core::{AgentStatus, SessionId};
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::agent::{permission, ready, settle, status, write};
use crate::support::{agent_screen, frame, open, use_fake_agent, wait_until};

const ESC: &str = "^[";
const DELETES_A_LINE: &str = "^U";

fn drain(cx: &mut VisualTestContext) {
    for _ in 0..15 {
        std::thread::sleep(Duration::from_millis(20));
        frame(cx);
    }
}

fn escapes_are(wanted: usize, shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) {
    let heard = |cx: &mut VisualTestContext| agent_screen(shell, id, cx).matches(ESC).count();
    wait_until(cx, "the escapes to reach the agent", |cx| {
        heard(cx) >= wanted
    });
    drain(cx);
    assert_eq!(heard(cx), wanted, "and no more of them");
}

fn pause(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(1100));
    frame(cx);
}

#[gpui_kit::test]
fn stop_sends_one_escape_and_not_twice_within_a_second(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    cx.update(|window, _| assert!(window.try_find(ids::COMPOSER_STOP).is_none()));

    status(&shell, id, AgentStatus::Working, cx);
    cx.update(|window, cx| window.click(ids::COMPOSER_STOP, cx));
    wait_until(cx, "the escape to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains(ESC)
    });
    cx.update(|window, cx| window.click(ids::COMPOSER_STOP, cx));
    write(cx, "", "escape");
    escapes_are(1, &shell, id, cx);

    pause(cx);
    write(cx, "", "escape");
    escapes_are(2, &shell, id, cx);
}

#[gpui_kit::test]
fn escape_closes_what_is_open_before_it_stops_the_agent(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);

    write(cx, "/", "");
    cx.update(|window, cx| {
        assert!(window.try_find(ids::SLASH_LIST).is_some());
        window.press("escape", cx);
    });
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::SLASH_LIST).is_none()));
    escapes_are(0, &shell, id, cx);

    write(cx, "/goal", "");
    frame(cx);
    cx.update(|window, cx| window.press("enter", cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::COMPOSER_GOAL_CANCEL).is_some()));
    cx.update(|window, cx| window.press("escape", cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::COMPOSER_GOAL_CANCEL).is_none()));
    escapes_are(0, &shell, id, cx);

    cx.update(|window, cx| window.click(ids::COMPOSER_CHOICES, cx));
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::EFFORT_PANEL).is_some());
        window.press("escape", cx);
    });
    settle(cx);
    cx.update(|window, _| assert!(window.try_find(ids::EFFORT_PANEL).is_none()));
    escapes_are(0, &shell, id, cx);
}

#[gpui_kit::test]
fn nothing_is_stopped_while_a_card_waits_for_an_answer(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    permission(&shell, id, cx);

    cx.update(|window, _| assert!(window.try_find(ids::COMPOSER_STOP).is_none()));
    write(cx, "", "escape");
    escapes_are(0, &shell, id, cx);
}

#[gpui_kit::test]
fn a_message_after_a_stop_clears_what_claude_gave_back(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "", "escape");
    escapes_are(1, &shell, id, cx);

    status(&shell, id, AgentStatus::Idle, cx);
    write(cx, "right words", "enter");
    settle(cx);
    wait_until(cx, "the new message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("right words")
    });
    let screen = agent_screen(&shell, id, cx);
    let (before, _) = screen.split_once("right words").unwrap();
    assert!(before.ends_with(DELETES_A_LINE), "{screen}");
    let cleared = screen.matches(DELETES_A_LINE).count();

    settle(cx);
    write(cx, "and more", "enter");
    settle(cx);
    wait_until(cx, "the next message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("and more")
    });
    let screen = agent_screen(&shell, id, cx);
    assert_eq!(screen.matches(DELETES_A_LINE).count(), cleared, "{screen}");
}

#[gpui_kit::test]
fn queued_messages_wait_for_the_person_after_a_stop(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "then add tests", "enter");
    write(cx, "then push", "enter");
    cx.update(|window, _| assert!(window.try_find(ids::QUEUE_SEND).is_none()));
    write(cx, "", "escape");

    status(&shell, id, AgentStatus::Idle, cx);
    settle(cx);
    drain(cx);
    assert!(!agent_screen(&shell, id, cx).contains("then add tests"));
    cx.update(|window, cx| {
        assert!(window.try_find(ids::QUEUE).is_some());
        window.click(ids::QUEUE_SEND, cx);
    });
    settle(cx);
    wait_until(cx, "the first queued message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("then add tests")
    });
    assert!(!agent_screen(&shell, id, cx).contains("then push"));
}

#[gpui_kit::test]
fn the_stop_command_works_from_its_key(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    {
        let shell = shell.clone();
        cx.update(|window, cx| {
            shortcuts::bind_keys(cx);
            shortcuts::bind(&shell, window, cx);
        });
    }
    status(&shell, id, AgentStatus::Working, cx);
    cx.update(|window, cx| window.press("cmd-shift-.", cx));
    settle(cx);
    escapes_are(1, &shell, id, cx);
}

#[gpui_kit::test]
fn a_stop_with_nothing_queued_holds_no_later_queue(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "", "escape");
    status(&shell, id, AgentStatus::Idle, cx);
    settle(cx);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    view.update(cx, |view, cx| view.run_command("/review", cx));
    settle(cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "then add tests", "enter");
    cx.update(|window, _| assert!(window.try_find(ids::QUEUE_SEND).is_none()));

    status(&shell, id, AgentStatus::Idle, cx);
    settle(cx);

    wait_until(cx, "the queued message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("then add tests")
    });
}
