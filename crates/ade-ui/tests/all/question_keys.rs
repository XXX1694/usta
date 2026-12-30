use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, EventId, TraceKind, TracePayload};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, Focusable as _, TestAppContext, VisualTestContext};

use crate::composer_island::{
    CHECKS, Desk, UNTIL_IT_RESTS, answered, asked_event, asks, cx_reduces_motion, desk, island,
};
use crate::question_tall::{ANSWERS, a_small_window_asked_at_length, is_in_sight};
use crate::support::agent::{permission, written};
use crate::support::keys::{has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{feed, frame, trace};

const SAID_BEFORE: &str = "run the tests";

fn keyboard_in_the_box(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> bool {
    let shell = shell.clone();
    cx.update(|window, cx| {
        let composer = shell.read(cx).session().read(cx).composer().clone();
        composer.read(cx).focus_handle(cx).is_focused(window)
    })
}

fn cursor(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> usize {
    shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).cursor()
    })
}

fn state_of(desk: &mut Desk<'_>, card: EventId) -> (Option<usize>, bool) {
    desk.shell.read_with(desk.cx, |shell, cx| {
        let session = shell.session().read(cx);
        (session.choice(card), session.has_replied(card))
    })
}

fn into_the_box(desk: &mut Desk<'_>) {
    desk.cx.update(|window, cx| window.click(ids::COMPOSER, cx));
    frame(desk.cx);
}

fn asked_with_the_keyboard_in_the_box(cx: &mut TestAppContext) -> (Desk<'_>, EventId) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    into_the_box(&mut desk);
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
    (desk, card)
}

#[gpui_kit::test]
fn from_an_empty_box_the_arrow_up_goes_to_the_nearest_answer_and_chooses_nothing(
    cx: &mut TestAppContext,
) {
    let (mut desk, card) = asked_with_the_keyboard_in_the_box(cx);
    let last = CHECKS.len() - 1;
    desk.cx.update(|window, cx| {
        window.press("up", cx);
        window.press("enter", cx);
    });
    frame(desk.cx);
    assert!(has_focus(desk.cx, ids::question_option(card, last)));
    assert_eq!(
        state_of(&mut desk, card),
        (Some(last), false),
        "an arrow and Enter in one move send nothing: the first Enter only chooses"
    );
    assert_eq!(written(&desk.shell, desk.cx), "");
    press(desk.cx, "enter");
    assert_eq!(
        state_of(&mut desk, card),
        (Some(last), true),
        "the second Enter answers with the chosen one"
    );
}

#[gpui_kit::test]
fn from_an_empty_box_the_arrow_down_goes_to_the_first_answer_and_the_next_leads_on(
    cx: &mut TestAppContext,
) {
    let (mut desk, card) = asked_with_the_keyboard_in_the_box(cx);
    press(desk.cx, "down");
    assert!(has_focus(desk.cx, ids::question_option(card, 0)));
    assert_eq!(
        state_of(&mut desk, card),
        (None, false),
        "nothing is chosen yet"
    );
    press(desk.cx, "down");
    assert!(has_focus(desk.cx, ids::question_option(card, 1)));
    assert_eq!(state_of(&mut desk, card), (Some(1), false));
    press(desk.cx, "enter");
    assert_eq!(state_of(&mut desk, card), (Some(1), true));
}

#[gpui_kit::test]
fn a_letter_typed_on_an_answer_goes_back_into_the_box(cx: &mut TestAppContext) {
    let (mut desk, card) = asked_with_the_keyboard_in_the_box(cx);
    press(desk.cx, "up");
    assert!(!keyboard_in_the_box(&desk.shell, desk.cx));
    press(desk.cx, "n");
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
    assert_eq!(written(&desk.shell, desk.cx), "n", "the letter is not lost");
    assert_eq!(state_of(&mut desk, card), (None, false));
    press(desk.cx, "up");
    assert!(
        keyboard_in_the_box(&desk.shell, desk.cx),
        "the text keeps the arrows"
    );
}

#[gpui_kit::test]
fn in_a_box_with_text_the_arrows_and_enter_stay_with_the_text(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    into_the_box(&mut desk);
    desk.cx.update(|window, cx| window.input("one", cx));
    press(desk.cx, "shift-enter");
    desk.cx.update(|window, cx| window.input("two", cx));
    frame(desk.cx);
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);
    let text = written(&desk.shell, desk.cx);
    assert_eq!(text, "one\ntwo");
    assert_eq!(cursor(&desk.shell, desk.cx), text.len());

    press(desk.cx, "up");
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
    assert_eq!(
        state_of(&mut desk, card),
        (None, false),
        "no answer is chosen"
    );
    let above = cursor(&desk.shell, desk.cx);
    assert!(above <= "one".len(), "the cursor went a line up: {above}");
    press(desk.cx, "down");
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
    assert_eq!(cursor(&desk.shell, desk.cx), text.len());

    press(desk.cx, "enter");
    assert_eq!(
        state_of(&mut desk, card),
        (None, false),
        "Enter is no answer"
    );
    assert_eq!(
        written(&desk.shell, desk.cx),
        text,
        "the words wait for the answer above"
    );
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
}

fn said_before(desk: &mut Desk<'_>) {
    let prompt = trace(&desk.chat, TraceKind::Prompt, SAID_BEFORE)
        .with_payload(TracePayload::Text {
            text: SAID_BEFORE.to_owned(),
        })
        .finished();
    feed(
        &desk.shell,
        desk.cx,
        vec![BusEvent::Trace(Arc::new(prompt))],
    );
    pass(UNTIL_IT_RESTS, desk.cx);
}

#[gpui_kit::test]
fn the_answers_win_over_the_last_message_only_while_a_question_stands_below(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    said_before(&mut desk);
    into_the_box(&mut desk);
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);

    press(desk.cx, "up");
    assert_eq!(written(&desk.shell, desk.cx), "", "nothing is recalled");
    assert!(has_focus(
        desk.cx,
        ids::question_option(card, CHECKS.len() - 1)
    ));

    feed(
        &desk.shell,
        desk.cx,
        vec![answered(&asked_event(&desk.chat, card))],
    );
    pass(UNTIL_IT_RESTS, desk.cx);
    assert!(
        keyboard_in_the_box(&desk.shell, desk.cx),
        "the keyboard is back in the box"
    );
    press(desk.cx, "up");
    assert_eq!(written(&desk.shell, desk.cx), SAID_BEFORE);
}

#[gpui_kit::test]
fn under_a_request_in_the_chat_the_arrow_up_recalls_as_before(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    said_before(&mut desk);
    into_the_box(&mut desk);
    permission(&desk.shell, desk.chat.id, desk.cx);
    let_cards_rest(desk.cx);
    press(desk.cx, "up");
    assert!(keyboard_in_the_box(&desk.shell, desk.cx));
    assert_eq!(written(&desk.shell, desk.cx), SAID_BEFORE);
}

#[gpui_kit::test]
fn the_arrow_from_the_box_brings_the_answer_it_goes_to_into_sight(cx: &mut TestAppContext) {
    let (mut desk, card) = a_small_window_asked_at_length((880., 640.), 3, false, cx);
    into_the_box(&mut desk);
    let last = ids::question_option(card, ANSWERS - 1);
    assert!(!is_in_sight(desk.cx, last.clone()));
    press(desk.cx, "up");
    frame(desk.cx);
    assert!(has_focus(desk.cx, last.clone()));
    assert!(is_in_sight(desk.cx, last));
    press(desk.cx, "enter");
    assert_eq!(state_of(&mut desk, card), (Some(ANSWERS - 1), false));
    press(desk.cx, "enter");
    assert_eq!(state_of(&mut desk, card), (Some(ANSWERS - 1), true));
}

fn says_the_keys(cx: &mut VisualTestContext) -> bool {
    bounds(cx, ids::COMPOSER_ANSWER_KEYS).is_some()
}

#[gpui_kit::test]
fn the_box_under_a_question_names_the_keys_only_while_they_go_to_the_answers(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    assert!(!says_the_keys(desk.cx), "no question, no keys");
    into_the_box(&mut desk);
    let card = asks(&mut desk, false);
    let_cards_rest(desk.cx);
    let keys = island(desk.cx, ids::COMPOSER_ANSWER_KEYS);
    let words = island(desk.cx, ids::COMPOSER);
    let field = island(desk.cx, ids::ISLAND_COMPOSER);
    assert!(
        keys.top() >= words.top() && keys.bottom() <= words.bottom(),
        "{keys:?} in the line of the box {words:?}"
    );
    assert!(keys.right() <= words.right() && keys.left() > words.center().x);
    assert!(keys.bottom() <= field.bottom());

    desk.cx.update(|window, cx| window.input("2", cx));
    frame(desk.cx);
    assert!(!says_the_keys(desk.cx), "a box with text keeps its arrows");
    press(desk.cx, "backspace");
    assert!(says_the_keys(desk.cx));

    press(desk.cx, "down");
    press(desk.cx, "enter");
    press(desk.cx, "enter");
    assert_eq!(state_of(&mut desk, card), (Some(0), true));
    assert!(
        !says_the_keys(desk.cx),
        "an answer that is sent needs no keys"
    );
}

#[gpui_kit::test]
fn under_a_request_in_the_chat_the_box_names_no_keys(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    into_the_box(&mut desk);
    permission(&desk.shell, desk.chat.id, desk.cx);
    let_cards_rest(desk.cx);
    assert!(!says_the_keys(desk.cx));
}
