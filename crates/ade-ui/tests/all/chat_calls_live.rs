use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, ToolStatus, TraceEvent};
use ade_ui::ids;
use ade_words::{Tongue, here};
use chrono::{DateTime, TimeDelta};
use gpui_kit::base::test_support::texts;
use gpui_kit::{Bounds, ElementId, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::chat_calls::{Chat, call, chat};
use crate::support::pointer::bounds;
use crate::support::settings::choose;
use crate::support::{feed, frame, later, open_session, project, session, wait_until};

const WIDTHS: [f32; 6] = [1440., 1200., 1080., 980., 920., 880.];
const OF_THE_MENU_THE_LAST_OF_FOUR: usize = 4;

fn at(second: i64, event: TraceEvent, lasted: Option<i64>) -> TraceEvent {
    let began = DateTime::from_timestamp(1_790_100_000 + second, 0).unwrap();
    let ended = lasted.map(|lasted| began + TimeDelta::milliseconds(lasted));
    event.with_timestamps(began, ended)
}

fn tells(chat: &mut Chat<'_>, event: &TraceEvent) {
    let told = vec![BusEvent::Trace(Arc::new(event.clone()))];
    feed(&chat.shell, chat.cx, told);
}

fn shown(chat: &mut Chat<'_>) -> Option<(usize, usize)> {
    let view = chat.view.clone();
    frame(chat.cx);
    view.read_with(chat.cx, |view, _| view.calls_shown())
}

fn waits_for(chat: &mut Chat<'_>, wanted: usize) {
    let view = chat.view.clone();
    wait_until(chat.cx, &format!("{wanted} calls in the feed"), |cx| {
        later(cx);
        frame(cx);
        view.read_with(cx, |view, _| view.calls_shown()) == Some((wanted, wanted))
    });
}

#[gpui_kit::test]
fn a_call_that_comes_while_the_feed_is_open_joins_it_after_a_breath(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.opens_the_feed();
    let all = chat.calls.len();
    let (first, _, _) = chat.calls[0];
    let of = chat.of.clone();
    let mut came = Vec::new();
    for second in 0..3 {
        let found = call(&of, "github: search_issues", ToolStatus::Completed);
        let found = at(second, found, Some(700));
        tells(&mut chat, &found);
        came.push(found.id);
    }
    assert_eq!(shown(&mut chat), Some((all, all)), "no reading for a step");
    assert!(chat.is_there(ids::timeline_row(first)), "what it has stays");
    assert!(!chat.is_there(ids::timeline_row(came[0])));

    waits_for(&mut chat, all + 3);
    for call in came {
        assert!(chat.is_there(ids::timeline_row(call)), "{call}");
    }
    assert!(chat.is_there(ids::timeline_row(first)));
    let told = chat.label(ids::CHAT_CALLS_COUNT);
    let wanted = format!("{} MCP calls · ", all + 3);
    assert!(told.starts_with(&wanted), "{told}");
}

#[gpui_kit::test]
fn the_chooser_shows_a_mark_nobody_sees_in_the_name_of_a_server(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.opens_the_feed();
    let all = chat.calls.len();
    let of = chat.of.clone();
    let turned = call(&of, "ab\u{202e}dc: get_page", ToolStatus::Completed);
    let turned = at(0, turned, Some(300));
    tells(&mut chat, &turned);
    waits_for(&mut chat, all + 1);

    choose(
        ids::CHAT_CALLS_SERVER,
        OF_THE_MENU_THE_LAST_OF_FOUR,
        chat.cx,
    );
    let view = chat.view.clone();
    wait_until(chat.cx, "the one call of that server", |cx| {
        frame(cx);
        view.read_with(cx, |view, _| view.calls_shown()) == Some((1, all + 1))
    });
    assert!(chat.is_there(ids::timeline_row(turned.id)));
    assert_eq!(chat.label(ids::CHAT_CALLS_SERVER), "Ab⟨U+202E⟩dc");
}

#[gpui_kit::test]
fn a_call_that_ends_says_so_in_the_feed_at_once(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    chat.opens_the_feed();
    let all = chat.calls.len();
    let of = chat.of.clone();
    let runs = call(&of, "github: search_issues", ToolStatus::Running);
    let runs = at(0, runs, None);
    tells(&mut chat, &runs);
    waits_for(&mut chat, all + 1);
    let row = ids::timeline_row(runs.id);
    let before = chat.label(row.clone());
    assert!(before.contains(" · running"), "{before}");

    let ended = call(&of, "github: search_issues", ToolStatus::Completed);
    let ended = at(0, runs.clone().with_payload(ended.payload), Some(900));
    tells(&mut chat, &ended);
    frame(chat.cx);
    let after = chat.label(row);
    assert!(after.contains(" · done · "), "{after}");
    assert!(!after.contains("running"), "{after}");
}

#[gpui_kit::test]
fn the_feed_of_one_session_does_not_stand_over_another(cx: &mut TestAppContext) {
    let mut chat = chat(cx);
    let other = session(&project("harbor_app"), "Receipts", AgentStatus::Idle);
    let told = vec![BusEvent::Session(Arc::new(other.clone()))];
    feed(&chat.shell, chat.cx, told);
    chat.opens_the_feed();
    assert!(chat.is_there(ids::CHAT_CALLS));

    open_session(&chat.shell, chat.cx, other.id);
    frame(chat.cx);
    let view = chat.view.clone();
    assert!(!view.read_with(chat.cx, |view, _| view.is_showing_the_calls()));
    assert!(!chat.is_there(ids::CHAT_CALLS), "the bar went with it");
    assert!(!chat.is_there(ids::CHAT_CALLS_LIST), "and the calls");

    open_session(&chat.shell, chat.cx, chat.of.id);
    frame(chat.cx);
    assert!(
        !chat.is_there(ids::CHAT_CALLS),
        "and it is not back by itself"
    );
}

struct Part {
    text: String,
    place: Bounds<Pixels>,
    is_seen: bool,
}

fn parts(cx: &mut VisualTestContext) -> Vec<Part> {
    frame(cx);
    let count = ElementId::from(ids::CHAT_CALLS_COUNT);
    cx.update(|window, _| {
        let drawn = texts(window).into_iter();
        let drawn = drawn.filter(|text| text.path().contains(&count));
        let part = |text: gpui_kit::base::test_support::TextSnapshot| Part {
            text: text.text().to_owned(),
            place: text.bounds(),
            is_seen: text.visible(),
        };
        drawn.map(part).collect()
    })
}

#[gpui_kit::test]
fn a_narrow_bar_gives_up_whole_parts_of_the_sum_and_never_the_count(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let mut chat = chat(cx);
    chat.opens_the_feed();
    let whole = chat.label(ids::CHAT_CALLS_COUNT);
    let said: Vec<&str> = whole.split(" · ").collect();
    assert_eq!(said.len(), 3, "{whole}");
    let mut fewest = said.len();
    for width in WIDTHS {
        chat.cx.simulate_resize(size(px(width), px(640.)));
        frame(chat.cx);
        let room = bounds(chat.cx, ids::CHAT_CALLS_COUNT).unwrap();
        let all = parts(chat.cx);
        let written: Vec<String> = all
            .iter()
            .map(|part| part.text.trim_start_matches("· ").to_owned())
            .collect();
        assert_eq!(written, said, "every part is a whole one at {width}");
        let seen: Vec<&Part> = all.iter().filter(|part| part.is_seen).collect();
        for (part, wanted) in seen.iter().zip(&said) {
            assert!(part.text.ends_with(wanted), "{} at {width}", part.text);
            let (left, right) = (part.place.left(), part.place.right());
            assert!(
                left >= room.left() && right <= room.right() + px(0.5),
                "{} is cut at {width}: {left}..{right} in {room:?}",
                part.text
            );
            assert!(
                part.place.top() >= room.top() - px(0.5)
                    && part.place.bottom() <= room.bottom() + px(0.5),
                "{} hangs out of its line at {width}",
                part.text
            );
        }
        assert!(!seen.is_empty(), "the count of calls is gone at {width}");
        fewest = fewest.min(seen.len());
        assert_eq!(chat.label(ids::CHAT_CALLS_COUNT), whole, "spoken whole");
    }
    assert!(fewest < said.len(), "no width here was narrow enough");

    chat.cx.simulate_resize(size(px(1440.), px(900.)));
    let view = chat.view.clone();
    view.update(chat.cx, |view, cx| {
        view.choose_the_server_of_calls(Some("usta".to_owned()), cx);
    });
    let short = parts(chat.cx);
    assert_eq!(short.len(), 2, "no failed call of Usta, so no such part");
    assert!(short.iter().all(|part| part.is_seen), "room for all of it");
}
