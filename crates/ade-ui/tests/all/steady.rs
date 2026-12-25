use std::cell::Cell;
use std::fmt::Write as _;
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
use crate::support::wheel::Hand;
use crate::support::{command, feed};

const TURNS: usize = 28;
const STEPS_OF_A_TURN: usize = 14;
const MOST_STEPS: usize = 2_000;
const STROKES: [f32; 6] = [18., 64., 240., 150., 37.5, 320.];

fn paragraph(number: usize) -> String {
    format!(
        "Разблокировка по отпечатку {number} проверяет ключ в связке, и только потом открывает счёт. \
         Если ключ сменился, приложение просит код ещё раз, а прежний ключ `biometric_key_{number}` \
         стирает. **Ничего** не уходит в сеть, пока человек не подтвердил вход, даже строка журнала.\n\n"
    )
}

fn table(rows: usize) -> String {
    let head = "| Файл | Было | Стало | Что изменилось |\n| - | - | - | - |\n";
    let rows = (0..rows).map(|row| {
        format!(
            "| `lib/unlock_{row}.dart` | {row} мс | {} мс | проверка ключа вынесена |\n",
            row * 3
        )
    });
    format!("{head}{}\n", rows.collect::<String>())
}

fn code(lines: usize) -> String {
    let lines = (0..lines).map(|line| format!("    let step_{line} = unlock(key, {line})?;\n"));
    format!(
        "```rust\nfn unlock_all(key: &Key) -> Result<()> {{\n{}}}\n```\n\n",
        lines.collect::<String>()
    )
}

fn diagram(number: usize, nodes: usize) -> String {
    let mut told = String::from("```mermaid\nflowchart TD\n");
    for node in 1..nodes {
        let _ = writeln!(
            told,
            "  N{}[Шаг {number}.{}] --> N{node}[Шаг {number}.{node}]",
            node / 2,
            node / 2
        );
    }
    told + "```\n\n"
}

fn answer(number: usize) -> String {
    let mut told = format!("## Ответ {number}\n\n{}", paragraph(number));
    if number.is_multiple_of(4) {
        return told;
    }
    told +=
        "- ключ лежит в связке\n- код спрашивается один раз\n  - и второй, если ключ сменился\n\n";
    told += &table(3 + number % 5);
    if number % 4 >= 2 {
        told += &code(8 + number);
        told += &(0..4)
            .map(|at| paragraph(number * 10 + at))
            .collect::<String>();
        told += "![Снимок экрана](https://example.com/unlock.png)\n\n";
    }
    if number % 4 == 3 {
        told += &diagram(number, 4);
        told += "### Почему так\n\n";
        told += &(0..12)
            .map(|at| paragraph(number * 100 + at))
            .collect::<String>();
        told += "1. собрать\n2. проверить\n3. выпустить\n";
    }
    told
}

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
