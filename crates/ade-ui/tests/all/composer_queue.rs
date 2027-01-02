use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, Cause, SessionId, TaskSession, TraceKind, TracePayload, Trouble,
    enclosed,
};
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::agent::{ready, settle, status, write, written};
use crate::support::keys::ALL_OF_IT;
use crate::support::shelf::chat;
use crate::support::{
    agent_screen, cockpit, feed, frame, open, quitting_warns, trace, use_fake_agent, wait_until,
};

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

#[gpui_kit::test]
fn a_queue_goes_on_after_a_command_that_starts_no_turn(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "/model opus", "enter");
    write(cx, "then add tests", "enter");

    status(&shell, id, AgentStatus::Idle, cx);
    settle(cx);
    wait_until(cx, "the command to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/model opus")
    });
    cx.executor().advance_clock(Duration::from_secs(4));
    settle(cx);
    wait_until(cx, "the queued message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("then add tests")
    });
}

#[gpui_kit::test]
fn a_queued_message_keeps_its_id_when_the_one_before_it_is_sent(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "then add tests", "enter");
    write(cx, "then push", "enter");
    cx.update(|window, _| {
        assert!(window.try_find(ids::queued(id, 0)).is_some());
        assert!(window.try_find(ids::queued(id, 1)).is_some());
    });

    status(&shell, id, AgentStatus::Idle, cx);
    settle(cx);

    cx.update(|window, _| {
        assert!(window.try_find(ids::queued(id, 0)).is_none());
        assert!(window.try_find(ids::queued(id, 1)).is_some());
    });
}

#[gpui_kit::test]
fn the_way_up_takes_the_last_message_back_out_of_the_queue(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "then add tests", "enter");
    write(cx, "then push", "enter");

    cx.simulate_keystrokes("up");
    settle(cx);
    assert_eq!(written(&shell, cx), "then push");
    cx.update(|window, _| {
        assert!(window.try_find(ids::queued(id, 0)).is_some());
        assert!(window.try_find(ids::queued(id, 1)).is_none());
    });
}

fn is_queued(id: SessionId, place: u64, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| window.try_find(ids::queued(id, place)).is_some())
}

fn was_sent(shell: &Entity<Shell>, id: SessionId, text: &str, cx: &mut VisualTestContext) {
    let cockpit = cockpit(shell, cx);
    let session = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    let text = TracePayload::Text {
        text: text.to_owned(),
    };
    let prompt = trace(&session, TraceKind::Prompt, "a prompt").with_payload(text);
    feed(
        shell,
        cx,
        vec![BusEvent::Trace(Arc::new(prompt.finished()))],
    );
}

fn is_refused(shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) {
    let cockpit = cockpit(shell, cx);
    let mut now = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    now.agent_status = AgentStatus::NeedsYou;
    now.trouble = Some(Trouble::new(Cause::Refused));
    now.touch();
    now.updated_at += chrono::Duration::milliseconds(5);
    feed(shell, cx, vec![BusEvent::Session(Arc::new(now))]);
}

#[gpui_kit::test]
fn a_refused_message_comes_back_to_be_changed_and_the_queue_stays(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    was_sent(&shell, id, "look at the report", cx);
    was_sent(&shell, id, "read the whole dump", cx);
    write(cx, "then push", "enter");
    is_refused(&shell, id, cx);
    settle(cx);

    cx.update(|window, cx| window.click(ids::SESSION_NOTICE_MAIN, cx));
    settle(cx);
    assert_eq!(written(&shell, cx), "read the whole dump");
    assert!(is_queued(id, 0, cx), "the queue is left alone");

    cx.update(|window, cx| window.click(ids::SESSION_NOTICE_MAIN, cx));
    settle(cx);
    assert_eq!(written(&shell, cx), "read the whole dump");
}

#[gpui_kit::test]
fn the_way_down_keeps_what_came_out_of_the_queue(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    was_sent(&shell, id, "run the tests", cx);
    write(cx, "run the tests", "enter");
    is_refused(&shell, id, cx);
    settle(cx);
    cx.update(|window, cx| window.click(ids::SESSION_NOTICE_MAIN, cx));
    settle(cx);
    assert_eq!(written(&shell, cx), "run the tests");
    cx.update(|window, cx| {
        window.press(ALL_OF_IT, cx);
        window.press("backspace", cx);
    });
    settle(cx);
    assert!(is_queued(id, 0, cx));

    cx.simulate_keystrokes("up");
    settle(cx);
    assert_eq!(written(&shell, cx), "run the tests");
    assert!(!is_queued(id, 0, cx));
    cx.simulate_keystrokes("down");
    settle(cx);
    assert_eq!(written(&shell, cx), "run the tests");
}

#[gpui_kit::test]
fn the_way_up_brings_the_files_of_a_message_back_too(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    status(&chat.shell, chat.id, AgentStatus::Working, chat.cx);
    let shot = chat.picture("a.png");
    chat.drops(vec![shot.clone()]);
    write(chat.cx, "look", "enter");
    assert!(is_queued(chat.id, 0, chat.cx));
    assert!(chat.attached().is_empty());

    chat.cx.simulate_keystrokes("up");
    settle(chat.cx);
    assert_eq!(written(&chat.shell, chat.cx), "look");
    assert_eq!(chat.attached(), [shot]);
    assert!(!is_queued(chat.id, 0, chat.cx));
}

#[gpui_kit::test]
fn a_queued_message_names_what_goes_with_it(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let notes = folder.path().join("notes.md");
    std::fs::write(&notes, "Prices are in cents.").unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    let draft = enclosed::enclose("", [notes.to_string_lossy()]);
    cockpit.update(cx, |cockpit, cx| cockpit.offer_draft(id, draft, cx));
    frame(cx);
    write(cx, "read this", "enter");
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::queued(id, 0)).is_some());
        let drawn = texts(window);
        let is_named = drawn.iter().any(|text| text.text() == "notes.md");
        assert!(is_named, "the message says what goes with it");
    });
}

#[gpui_kit::test]
fn the_quit_warning_counts_the_queued_messages(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "then add tests", "enter");
    write(cx, "then push", "enter");

    let warned = cx.update(|_, cx| quitting_warns(&cockpit, cx)).unwrap();
    assert!(
        warned.ends_with("2 queued messages will be lost."),
        "{warned}"
    );

    status(&shell, id, AgentStatus::Idle, cx);
    settle(cx);
    let warned = cx.update(|_, cx| quitting_warns(&cockpit, cx)).unwrap();
    assert!(
        warned.ends_with("One queued message will be lost."),
        "{warned}"
    );
}

#[gpui_kit::test]
fn a_new_message_goes_behind_the_ones_that_wait(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    status(&shell, id, AgentStatus::Working, cx);
    write(cx, "alpha", "enter");
    write(cx, "beta", "enter");
    status(&shell, id, AgentStatus::Idle, cx);
    settle(cx);

    write(cx, "gamma", "enter");
    for last in ["beta", "gamma"] {
        cx.executor().advance_clock(Duration::from_secs(4));
        settle(cx);
        settle(cx);
        wait_until(cx, last, |cx| agent_screen(&shell, id, cx).contains(last));
    }

    let screen = agent_screen(&shell, id, cx);
    let at = |word: &str| screen.find(word).unwrap();
    assert!(
        at("alpha") < at("beta") && at("beta") < at("gamma"),
        "{screen}"
    );
}
