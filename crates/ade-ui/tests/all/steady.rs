use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    App, InputEvent as _, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, Window,
    point, px,
};

use crate::pages::{Chat, chat_of, spoken};
use crate::support::answers::{answer, diagram, paragraph};
use crate::support::wheel::Hand;
use crate::support::{command, feed};

const TURNS: usize = 21;
const STEPS_OF_A_TURN: usize = 14;
const MOST_STEPS: usize = 2_000;
const STROKES: [f32; 6] = [18., 64., 240., 150., 37.5, 320.];

fn turn(of: &TaskSession, number: usize) -> Vec<TraceEvent> {
    let mut events = vec![
        spoken(of, TraceKind::Message, answer(number)),
        spoken(of, TraceKind::Prompt, format!("задача {number}")),
    ];
    events.extend((0..STEPS_OF_A_TURN).map(|step| match step % 7 {
        6 => spoken(
            of,
            TraceKind::Message,
            format!("Шаг {number}.{step} готов."),
        ),
        _ => command(of, "make test"),
    }));
    events
}

fn long_chat(of: &TaskSession) -> Vec<TraceEvent> {
    let turns = (0..TURNS).flat_map(|number| turn(of, number));
    turns
        .chain([spoken(of, TraceKind::Message, answer(TURNS + 3))])
        .collect()
}

fn hand_over(chat: &Chat) -> Hand {
    Hand::over(chat.events.iter().cloned().map(Arc::new).collect())
}

fn goes_through(hand: &mut Hand, to: f32, chat: &Chat, cx: &mut VisualTestContext) -> f32 {
    let mut whole = 0.;
    for step in 0..MOST_STEPS {
        let by = STROKES[step % STROKES.len()] * to;
        let went = hand.rolls(by, cx);
        whole += went;
        if went.abs() < 1. && (to < 0. || !chat.has_earlier(cx)) {
            return whole;
        }
    }
    panic!("the end of the chat was not reached, {whole} pt behind");
}

#[gpui_kit::test]
fn a_long_answer_goes_exactly_as_far_as_the_wheel(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, long_chat, cx);
    assert!(chat.has_earlier(cx), "the chat takes more than a page");
    let mut hand = hand_over(&chat);
    let up = goes_through(&mut hand, 1., &chat, cx);
    let down = goes_through(&mut hand, -1., &chat, cx);
    println!("STEADY {up:.0} pt up, {down:.0} pt down");
    assert!(up > 10_000., "{up}");
    hand.held_steady();
}

fn turns_the_wheel(by: f32, window: &mut Window, cx: &mut App) {
    let position = window.find(ids::SESSION_TIMELINE).bounds().center();
    let event = ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..ScrollEvent::default()
    };
    window.dispatch_event(event.to_platform_input(), cx);
}

#[gpui_kit::test]
fn a_page_that_comes_between_two_frames_moves_nothing(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, long_chat, cx);
    let mut hand = hand_over(&chat);
    let came = Rc::new(Cell::new(0));
    let (seen, rows, session) = (Rc::clone(&came), Cell::new(chat.rows(cx)), chat.session.id);
    let follows = cx.update(|window, cx| {
        window.observe(&chat.cockpit, cx, move |cockpit, window, cx| {
            let told = cockpit.read(cx).state().timeline(session);
            let now = told.map_or(0, |told| told.len());
            if rows.replace(now) < now {
                seen.set(seen.get() + 1);
                window.defer(cx, |window, cx| turns_the_wheel(30., window, cx));
            }
        })
    });
    let mut pages = 0;
    for step in 0..MOST_STEPS {
        let by = STROKES[step % STROKES.len()];
        let was = came.get();
        hand.rolls_while(by, |_| (), || if came.get() > was { 30. } else { 0. }, cx);
        pages += came.get() - was;
        if !chat.has_earlier(cx) {
            break;
        }
    }
    drop(follows);
    assert!(pages > 0, "no page came");
    hand.held_steady();
}

fn grown(event: &TraceEvent, words: &str) -> TraceEvent {
    let mut event = event.clone();
    event.payload = TracePayload::Text {
        text: words.to_owned(),
    };
    event
}

#[gpui_kit::test]
fn an_answer_that_is_being_written_leaves_the_reader_alone(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Working, long_chat, cx);
    let mut hand = hand_over(&chat);
    let whole = answer(TURNS + 3) + &answer(TURNS + 7);
    let words: Vec<char> = whole.chars().collect();
    let written = spoken(&chat.session, TraceKind::Message, String::new());
    let part = |share: usize| -> String { words[..words.len() * share / 60].iter().collect() };
    let told = |event: TraceEvent| vec![BusEvent::Trace(Arc::new(event))];
    feed(&chat.shell, cx, told(grown(&written, &part(12))));
    hand.hears(Arc::new(written.clone()));
    hand.grows = Some(written.id);
    for by in [120., 90., 45.] {
        hand.rolls(by, cx);
    }
    for share in 13..=60 {
        let by = match share % 12 {
            0..6 => STROKES[share % 3],
            _ => -STROKES[share % 3],
        };
        let next = grown(&written, &part(share));
        let more = command(&chat.session, "make lint");
        hand.rolls_while(
            by,
            |cx| {
                feed(&chat.shell, cx, told(next));
                if share.is_multiple_of(5) {
                    feed(&chat.shell, cx, told(more));
                }
            },
            || 0.,
            cx,
        );
    }
    hand.held_steady();
}

#[gpui_kit::test]
fn a_large_diagram_in_an_answer_takes_its_room_out_of_sight(cx: &mut TestAppContext) {
    let told = |of: &TaskSession| {
        let answers = (0..14).map(|number| {
            let told = format!(
                "{}{}{}",
                paragraph(number),
                diagram(number, 18 + number),
                paragraph(number + 50)
            );
            spoken(of, TraceKind::Message, told)
        });
        answers.collect()
    };
    let (chat, cx) = chat_of(AgentStatus::Done, told, cx);
    let mut hand = hand_over(&chat);
    goes_through(&mut hand, 1., &chat, cx);
    goes_through(&mut hand, -1., &chat, cx);
    hand.held_steady();
}
