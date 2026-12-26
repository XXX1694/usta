use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TraceKind, TracePayload};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::agent::written;
use crate::support::{feed, frame, open, open_session, project, session, trace};

const ASKED: [&str; 3] = ["add the\nunlock screen", "/review", "run the tests"];

fn asked(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    asked_for(&ASKED, cx)
}

fn asked_for<'a>(
    texts: &[&str],
    cx: &'a mut TestAppContext,
) -> (Entity<Shell>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let chat = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let id = chat.id;
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(chat.clone())),
    ];
    for text in texts {
        let prompt = trace(&chat, TraceKind::Prompt, text)
            .with_payload(TracePayload::Text {
                text: (*text).to_owned(),
            })
            .finished();
        events.push(BusEvent::Trace(Arc::new(prompt)));
    }
    feed(&shell, cx, events);
    open_session(&shell, cx, id);
    cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    (shell, cx)
}

fn press(shell: &Entity<Shell>, cx: &mut VisualTestContext, key: &str) -> String {
    cx.update(|window, cx| window.press(key, cx));
    frame(cx);
    written(shell, cx)
}

#[gpui_kit::test]
fn arrows_walk_the_earlier_prompts_and_come_back_to_empty(cx: &mut TestAppContext) {
    let (shell, cx) = asked(cx);
    assert_eq!(press(&shell, cx, "up"), "run the tests");
    assert_eq!(press(&shell, cx, "up"), "/review");
    cx.update(|window, _| assert!(window.try_find(ids::SLASH_LIST).is_none()));
    assert_eq!(press(&shell, cx, "up"), "add the\nunlock screen");
    assert_eq!(press(&shell, cx, "up"), "add the\nunlock screen");
    assert_eq!(press(&shell, cx, "down"), "/review");
    assert_eq!(press(&shell, cx, "down"), "run the tests");
    assert_eq!(press(&shell, cx, "down"), "");
    assert_eq!(press(&shell, cx, "down"), "");
}

#[gpui_kit::test]
fn the_word_to_go_on_comes_back_when_a_person_wrote_it(cx: &mut TestAppContext) {
    let (shell, cx) = asked_for(&["run the tests", "continue"], cx);
    assert_eq!(press(&shell, cx, "up"), "continue");
    assert_eq!(press(&shell, cx, "up"), "run the tests");
}

#[gpui_kit::test]
fn an_edited_or_typed_message_keeps_its_arrows(cx: &mut TestAppContext) {
    let (shell, cx) = asked(cx);
    assert_eq!(press(&shell, cx, "up"), "run the tests");
    cx.update(|window, cx| window.input(" twice", cx));
    frame(cx);
    assert_eq!(press(&shell, cx, "up"), "run the tests twice");
    assert_eq!(press(&shell, cx, "down"), "run the tests twice");

    cx.update(|window, cx| {
        window.press("cmd-a", cx);
        window.input("half a thought", cx);
    });
    frame(cx);
    assert_eq!(press(&shell, cx, "up"), "half a thought");
}

#[gpui_kit::test]
fn moving_the_cursor_in_a_recalled_prompt_gives_the_arrows_back(cx: &mut TestAppContext) {
    let (shell, cx) = asked(cx);
    press(&shell, cx, "up");
    press(&shell, cx, "up");
    assert_eq!(press(&shell, cx, "up"), "add the\nunlock screen");
    press(&shell, cx, "left");
    assert_eq!(press(&shell, cx, "up"), "add the\nunlock screen");
    assert_eq!(press(&shell, cx, "down"), "add the\nunlock screen");
}
