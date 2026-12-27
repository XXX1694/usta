use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventBus, QuestionAnswer, SessionId, TaskSession, TraceEvent, TraceKind,
    TracePayload,
};
use ade_ui::{Shell, ids, toasts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

use crate::support::agent::{permission, ready, settle, status, write, written};
use crate::support::keys::{bind, press};
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{agent_screen, cockpit, feed, frame, open, trace, use_fake_agent};

const HELD_FOR: usize = 14;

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

fn enter(is_held: bool, cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke,
        is_held,
        prefer_character_input: false,
    });
    frame(cx);
}

fn let_go_of_enter(cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
    frame(cx);
}

fn asked(shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) -> TraceEvent {
    let session = cockpit(shell, cx).read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    let question =
        trace(&session, TraceKind::Question, "Which one?").with_payload(TracePayload::Question {
            request_id: "question-1".to_owned(),
            question: "Which one?".to_owned(),
            options: vec!["One".to_owned(), "Two".to_owned()],
            several: None,
            answer: None,
            about: Vec::new(),
            settled: None,
        });
    feed(shell, cx, vec![BusEvent::Trace(Arc::new(question.clone()))]);
    question
}

#[gpui_kit::test]
fn an_enter_that_answered_never_sends_the_draft_too(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let mut replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    write(cx, "half a thought", "");
    status(&shell, id, AgentStatus::NeedsYou, cx);
    let question = asked(&shell, id, cx);
    press(cx, "cmd-shift-a");
    let_cards_rest(cx);
    press(cx, "1");
    enter(false, cx);
    let mut heard = std::iter::from_fn(|| replies.try_recv()).map(|heard| format!("{heard:?}"));
    assert!(heard.any(|heard| heard.contains("Chosen { index: 0 }")));

    let mut answered = question;
    if let TracePayload::Question { answer, .. } = &mut answered.payload {
        *answer = Some(QuestionAnswer::Chosen { index: 0 });
    }
    let answered = answered.finished();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(answered))]);
    status(&shell, id, AgentStatus::Working, cx);
    for _ in 0..4 {
        pass(HELD_FOR, cx);
        enter(true, cx);
        assert_eq!(written(&shell, cx), "half a thought", "Enter is still held");
    }
    let_go_of_enter(cx);
    enter(false, cx);
    assert_eq!(written(&shell, cx), "half a thought", "one Enter too many");
    let_go_of_enter(cx);

    let_cards_rest(cx);
    enter(false, cx);
    assert_eq!(written(&shell, cx), "", "a meant Enter sends");
}
