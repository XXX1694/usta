use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, EventId, Picks, QuestionAnswer, TaskSession, TraceEvent};
use ade_core::{TraceKind, TracePayload};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    Bounds, ElementId, ScrollDelta, TestAppContext, VisualTestContext, point, px, size,
};

use crate::composer_island::{Desk, GROWS_FOR, UNTIL_IT_RESTS, cx_reduces_motion, desk, island};
use crate::question_below::sheet_that_folds;
use crate::support::keys::{has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{feed, frame, trace};

pub const ANSWERS: usize = 6;
const LEAST: (f32, f32) = (880., 684.);
const CHAT_KEEPS: f32 = 1. / 3.;
const A_NOTCH: f32 = 60.;
const MOST_NOTCHES: usize = 60;
const TWO_LINES_OF_THE_CHAT: f32 = 40.;
const FAR_BELOW: f32 = 10_000.;

fn at_length(of: &TaskSession, several: bool) -> TraceEvent {
    let words = "What should happen on a phone that has neither Face ID nor a fingerprint \
                 set up, when the person opens the app for the first time after an update \
                 and the old session token has already run out?";
    let answer = |at: usize| format!("Option number {at}: do the thing that is described here");
    let behind = |at: usize| format!("What stands behind option {at}, said in one more line");
    trace(of, TraceKind::Question, words).with_payload(TracePayload::Question {
        request_id: "question-long".to_owned(),
        question: words.to_owned(),
        options: (0..ANSWERS).map(answer).collect(),
        about: (0..ANSWERS).map(behind).collect(),
        several: several.then(Picks::default),
        answer: None,
        settled: None,
    })
}

pub fn asks_at_length(desk: &mut Desk<'_>, several: bool) -> EventId {
    let asked = at_length(&desk.chat, several);
    asks_this(desk, asked)
}

fn asks_this(desk: &mut Desk<'_>, asked: TraceEvent) -> EventId {
    let card = asked.id;
    let mut waits = desk.chat.clone();
    waits.agent_status = AgentStatus::NeedsYou;
    let events = vec![
        BusEvent::Session(Arc::new(waits)),
        BusEvent::Trace(Arc::new(asked)),
    ];
    feed(&desk.shell, desk.cx, events);
    let_cards_rest(desk.cx);
    card
}

pub fn a_small_window_asked_at_length(
    at: (f32, f32),
    larger: usize,
    several: bool,
    cx: &mut TestAppContext,
) -> (Desk<'_>, EventId) {
    let mut desk = desk(AgentStatus::Working, cx);
    cx_reduces_motion(desk.cx);
    desk.cx.simulate_resize(size(px(at.0), px(at.1)));
    for _ in 0..larger {
        press(desk.cx, "cmd-=");
    }
    let card = asks_at_length(&mut desk, several);
    (desk, card)
}

pub fn is_in_sight(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let window = cx.update(|window, _| window.viewport_size());
    let seen = island(cx, ids::ISLAND_ASKED);
    let near = px(1.);
    bounds(cx, id).is_some_and(|it| {
        it.top() >= seen.top() - near
            && it.bottom() <= seen.bottom() + near
            && seen.top() >= px(0.)
            && seen.bottom() <= window.height
    })
}

fn turns_the_wheel(cx: &mut VisualTestContext, by: f32) {
    cx.update(|window, cx| {
        let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
        window.scroll(ids::ISLAND_COMPOSER, delta, cx);
    });
    frame(cx);
    frame(cx);
}

fn wheels_to(cx: &mut VisualTestContext, id: ElementId, by: f32) {
    for _ in 0..MOST_NOTCHES {
        if is_in_sight(cx, id.clone()) {
            return;
        }
        turns_the_wheel(cx, by);
    }
    panic!("the wheel never brings {id:?} into the island");
}

fn the_island_keeps_its_limit(at: (f32, f32), cx: &mut VisualTestContext) {
    let centre = island(cx, ids::ISLAND_CENTRE);
    let chat = island(cx, ids::ISLAND_CHAT);
    let field = island(cx, ids::ISLAND_COMPOSER);
    let told = island(cx, ids::SESSION_TIMELINE);
    let words = island(cx, ids::COMPOSER);
    assert_eq!(field.bottom(), centre.bottom(), "{field:?} in {centre:?}");
    assert!(field.bottom() <= px(at.1) && field.top() > centre.top());
    assert!(
        chat.size.height >= centre.size.height * CHAT_KEEPS - px(1.),
        "the chat keeps its share: {chat:?} of {centre:?}"
    );
    assert!(
        told.size.height > px(TWO_LINES_OF_THE_CHAT),
        "what the agent said before stays in sight: {told:?}"
    );
    assert!(
        words.top() >= field.top() && words.bottom() <= field.bottom(),
        "the message box stays inside the island: {words:?} in {field:?}"
    );
}

fn a_tall_question_keeps_inside(at: (f32, f32), larger: usize, cx: &mut TestAppContext) {
    let (desk, card) = a_small_window_asked_at_length(at, larger, false, cx);
    let cx = &mut *desk.cx;
    the_island_keeps_its_limit(at, cx);
    let words = island(cx, ids::COMPOSER);
    let last = ids::question_option(card, ANSWERS - 1);
    let seen = island(cx, ids::ISLAND_ASKED);
    let asked = island(cx, ids::question_card(card));
    assert_eq!(asked.top(), seen.top(), "it begins at its first line");
    assert!(asked.bottom() > seen.bottom() && !is_in_sight(cx, last));

    for answer in 0..ANSWERS {
        wheels_to(cx, ids::question_option(card, answer), -A_NOTCH);
        assert_eq!(island(cx, ids::COMPOSER), words, "the box stands still");
    }
    wheels_to(cx, ids::question_action(card, "skip"), -A_NOTCH);
    the_island_keeps_its_limit(at, cx);
    wheels_to(cx, ids::question_option(card, 0), A_NOTCH);
    let_cards_rest(cx);

    press(cx, "cmd-shift-a");
    for answer in 0..ANSWERS {
        let row = ids::question_option(card, answer);
        assert!(
            has_focus(cx, row.clone()),
            "the keyboard is on answer {answer}"
        );
        frame(cx);
        assert!(
            is_in_sight(cx, row),
            "an arrow brings answer {answer} along"
        );
        press(cx, "down");
    }
    press(cx, "tab");
    frame(cx);
    assert!(
        is_in_sight(cx, ids::question_action(card, "skip")),
        "Tab brings what it stops on into sight"
    );
    press(cx, "shift-tab");
    press(cx, "2");
    let is_sent = desk.shell.read_with(desk.cx, |shell, cx| {
        shell.session().read(cx).has_replied(card)
    });
    assert!(
        is_sent,
        "a digit answers at once: what a key scrolled did not move under a hand"
    );
}

#[gpui_kit::test]
fn a_tall_question_scrolls_inside_its_island_in_a_wide_window(cx: &mut TestAppContext) {
    a_tall_question_keeps_inside((1440., 900.), 0, cx);
}

#[gpui_kit::test]
fn a_tall_question_scrolls_inside_its_island_in_the_smallest_window(cx: &mut TestAppContext) {
    a_tall_question_keeps_inside(LEAST, 0, cx);
}

#[gpui_kit::test]
fn a_tall_question_scrolls_inside_its_island_with_the_largest_text(cx: &mut TestAppContext) {
    a_tall_question_keeps_inside(LEAST, 3, cx);
}

#[gpui_kit::test]
fn a_digit_that_picks_one_of_several_brings_it_into_sight(cx: &mut TestAppContext) {
    let (mut desk, card) = a_small_window_asked_at_length(LEAST, 3, true, cx);
    press(desk.cx, "cmd-shift-a");
    let last = ids::question_option(card, ANSWERS - 1);
    assert!(!is_in_sight(desk.cx, last.clone()));
    press(desk.cx, "6");
    frame(desk.cx);
    let picks = desk
        .shell
        .read_with(desk.cx, |shell, cx| shell.session().read(cx).picks(card));
    let picks: Vec<usize> = picks.expect("several").indices().collect();
    assert_eq!(picks, [ANSWERS - 1]);
    assert!(is_in_sight(desk.cx, last), "what was picked is seen");
    the_island_keeps_its_limit(LEAST, desk.cx);
    let _ = &mut desk;
}

#[gpui_kit::test]
fn the_answer_to_a_tall_question_folds_from_no_taller_than_it_was_seen(cx: &mut TestAppContext) {
    let mut desk = desk(AgentStatus::Working, cx);
    desk.cx.simulate_resize(size(px(LEAST.0), px(LEAST.1)));
    let asked = at_length(&desk.chat, false);
    let card = asks_this(&mut desk, asked.clone());
    pass(UNTIL_IT_RESTS, desk.cx);
    let seen = island(desk.cx, ids::ISLAND_ASKED).size.height;
    let whole = island(desk.cx, ids::question_card(card)).size.height;
    assert!(whole > seen, "it stood taller than it was seen");
    let mut told = asked;
    if let TracePayload::Question { answer, .. } = &mut told.payload {
        *answer = Some(QuestionAnswer::Chosen { index: 1 });
    }
    feed(&desk.shell, desk.cx, vec![BusEvent::Trace(Arc::new(told))]);
    let mut folding = Vec::new();
    for _ in 0..GROWS_FOR {
        pass(1, desk.cx);
        let line = island(desk.cx, ids::question_card(card));
        let timeline = island(desk.cx, ids::SESSION_TIMELINE);
        let below = Bounds::new(timeline.origin, size(timeline.size.width, px(FAR_BELOW)));
        folding.extend(sheet_that_folds(desk.cx, below, line.top()));
    }
    let first = folding.first().copied().unwrap_or_default();
    assert!(
        first > 0. && px(first) <= seen,
        "the fold begins inside what was seen ({seen:?}): {folding:?}"
    );
}
