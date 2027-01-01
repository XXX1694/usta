use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceEvent, TraceKind};
use ade_ui::{Shell, ids};
use ade_words::{self as say, Tongue, here};
use gpui_kit::base::test_support::texts;
use gpui_kit::{Bounds, ElementId, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::pages::{chat_of, in_time, spoken};
use crate::support::pointer::bounds;
use crate::support::{feed, frame, open, open_session, project, session};

const ASKED: usize = 7;
const LONG: &str = "harbor_app_for_the_whole_crew_of_the_ship";
const WIDEST: usize = 1440;
const NARROWEST: usize = 480;

fn talk(of: &TaskSession, requests: usize) -> Vec<TraceEvent> {
    let turns = (0..requests).flat_map(|number| {
        [
            spoken(of, TraceKind::Prompt, format!("task {number}")),
            spoken(of, TraceKind::Message, format!("answer {number}")),
        ]
    });
    turns.collect()
}

fn chat_in<'a>(
    named: &str,
    requests: usize,
    cx: &'a mut TestAppContext,
) -> (Entity<Shell>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(WIDEST as f32), px(900.)));
    let home = project(named);
    let chat = session(&home, "Biometric unlock", AgentStatus::Idle);
    let mut events = vec![
        BusEvent::Project(Arc::new(home)),
        BusEvent::Session(Arc::new(chat.clone())),
    ];
    let said = in_time(talk(&chat, requests)).into_iter();
    events.extend(said.map(|event| BusEvent::Trace(Arc::new(event))));
    feed(&shell, cx, events);
    open_session(&shell, cx, chat.id);
    frame(cx);
    (shell, cx)
}

fn said_in_the_head(cx: &mut VisualTestContext) -> Vec<(String, Bounds<Pixels>)> {
    let head = ElementId::from(ids::SESSION_NAME);
    cx.update(|window, _| {
        let said = texts(window).into_iter();
        let said = said.filter(|text| text.path().contains(&head));
        said.map(|text| (text.text().to_owned(), text.bounds()))
            .collect()
    })
}

#[gpui_kit::test]
fn the_head_of_a_chat_counts_the_requests_of_its_line_in_words(cx: &mut TestAppContext) {
    let (chat, cx) = chat_of(AgentStatus::Done, |of| talk(of, ASKED), cx);
    cx.simulate_resize(size(px(WIDEST as f32), px(900.)));
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        chat.cockpit.update(cx, |_, cx| cx.notify());
        frame(cx);
        let counted = say::line::requests(ASKED);
        let said: Vec<String> = said_in_the_head(cx).into_iter().map(|it| it.0).collect();
        let last = said.last().expect("a line under the name");
        assert!(
            last.ends_with(&counted) && last.starts_with(" · "),
            "{tongue:?}: {counted} is the last word under the name: {said:?}"
        );
    }
    let line = chat.shell.read_with(cx, |shell, cx| {
        let line = shell.session().read(cx).line().clone();
        line.read(cx).places().len()
    });
    assert_eq!(line, ASKED, "as many signs as the word says");
}

#[gpui_kit::test]
fn a_chat_nobody_asked_anything_counts_nothing(cx: &mut TestAppContext) {
    let (_shell, cx) = chat_in("harbor_app", 0, cx);
    assert!(bounds(cx, ids::LINE).is_none(), "no line stands");
    assert!(
        bounds(cx, ids::SESSION_PLACE).is_some(),
        "the head is drawn"
    );
    assert!(bounds(cx, ids::SESSION_REQUESTS).is_none());
    let said: Vec<String> = said_in_the_head(cx).into_iter().map(|it| it.0).collect();
    assert_eq!(said, ["harbor_app"]);
}

#[gpui_kit::test]
fn a_narrow_head_lets_the_count_go_whole_before_it_cuts_the_place(cx: &mut TestAppContext) {
    let (_shell, cx) = chat_in(LONG, 3, cx);
    let place_at = |cx: &mut VisualTestContext| {
        let said = said_in_the_head(cx);
        let place = said.iter().find(|(text, _)| text == LONG);
        place.expect("the place is told").1.size.width
    };
    let whole = place_at(cx);
    let (mut stood, mut went_first, mut was_cut) = (false, false, false);
    for width in (NARROWEST..=WIDEST).rev().step_by(20) {
        cx.simulate_resize(size(px(width as f32), px(900.)));
        frame(cx);
        frame(cx);
        let row = bounds(cx, ids::SESSION_PLACE).expect("the line under the name");
        let count = bounds(cx, ids::SESSION_REQUESTS).expect("the count is laid out");
        let place = place_at(cx);
        if count.top() < row.bottom() {
            let is_whole = count.left() >= row.left() && count.right() <= row.right();
            assert!(is_whole, "no part of it at {width}: {count:?} in {row:?}");
            assert_eq!(place, whole, "it stands only beside a whole place: {width}");
            stood = true;
        } else {
            assert!(count.top() >= row.bottom(), "out of the row at {width}");
            went_first |= place == whole;
            was_cut |= place < whole;
        }
    }
    assert!(stood, "a wide head shows the count");
    assert!(went_first, "it goes while the place is still whole");
    assert!(was_cut, "and a head narrower still cuts the place");
}
