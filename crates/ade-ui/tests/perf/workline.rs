use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceKind, TracePayload};
use ade_ui::closed::{as_in_a_release, as_opened};
use ade_ui::ids;
use gpui_kit::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};

use super::overview::{overview, updates};
use super::{FRAMES, Frames, steps, wheel, within_budget};
use crate::support::pointer::bounds;
use crate::support::{cockpit, feed, open, open_session, project, session, trace};

const REQUESTS: usize = 60;
const STEPS_OF_A_REQUEST: usize = 40;
const ON_HOME: usize = 10;

fn asked(of: &TaskSession, number: usize) -> BusEvent {
    let text = format!("Take the total of step {number} out of the summary");
    let asked = trace(of, TraceKind::Prompt, &text).with_payload(TracePayload::Text { text });
    BusEvent::Trace(Arc::new(asked.finished()))
}

fn talk(cx: &mut TestAppContext) -> (Entity<ade_ui::Shell>, TaskSession, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Basket total", AgentStatus::Working);
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    feed(&shell, cx, known);
    open_session(&shell, cx, busy.id);
    for number in 0..REQUESTS {
        let from = number * STEPS_OF_A_REQUEST;
        let mut turn = vec![asked(&busy, number)];
        turn.extend(steps(&busy, from, STEPS_OF_A_REQUEST));
        feed(&shell, cx, turn);
    }
    (shell, busy, cx)
}

fn measures(names: [&'static str; 3], has_a_line: bool, cx: &mut TestAppContext) {
    let (shell, busy, cx) = talk(cx);
    assert_eq!(bounds(cx, ids::LINE).is_some(), has_a_line);
    let cockpit = cockpit(&shell, cx);
    let [stream, scroll, redraw] = names;
    let mut frames = Frames::new(stream);
    for at in 0..FRAMES {
        let next = REQUESTS * STEPS_OF_A_REQUEST + at;
        frames.frame(cx, |cx| feed(&shell, cx, steps(&busy, next, 1)));
    }
    within_budget(frames.report(), "a talk of sixty requests");
    let mut frames = Frames::new(scroll);
    for at in 0..FRAMES {
        let by = if at < FRAMES / 2 { 240. } else { -240. };
        frames.frame(cx, |cx| wheel(cx, ids::SESSION_TIMELINE, by));
    }
    within_budget(frames.report(), "a scrolled talk of sixty requests");
    let mut frames = Frames::new(redraw);
    for _ in 0..FRAMES {
        frames.frame(cx, |cx| cockpit.update(cx, |_, cx| cx.notify()));
    }
    within_budget(frames.report(), "a redrawn talk of sixty requests");
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_talk_with_its_line_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let names = ["line_stream", "line_scroll", "line_redraw"];
    as_opened(|| measures(names, true, cx));
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_talk_without_its_line_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let names = ["no_line_stream", "no_line_scroll", "no_line_redraw"];
    as_in_a_release(|| measures(names, false, cx));
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn the_pointer_on_the_line_is_answered_within_the_frame_budget(cx: &mut TestAppContext) {
    as_opened(|| leads(cx));
}

fn leads(cx: &mut TestAppContext) {
    let (_, _, cx) = talk(cx);
    let band = bounds(cx, ids::LINE).expect("the line stands");
    let mut frames = Frames::new("line_pointed_at");
    for at in 0..FRAMES {
        let along = band.size.width * (at % REQUESTS) as f32 / REQUESTS as f32;
        let place = point(band.left() + along, band.center().y + px(0.));
        frames.drawn_by_itself(cx, |cx| {
            cx.simulate_mouse_move(place, None, Modifiers::default());
        });
    }
    within_budget(frames.report(), "a hand on the line");
}

fn measures_home(name: &'static str, has_a_line: bool, cx: &mut TestAppContext) {
    let (shell, sessions, cx) = overview(cx);
    for session in &sessions {
        for number in 0..ON_HOME {
            let mut turn = vec![asked(session, number)];
            turn.extend(steps(
                session,
                number * STEPS_OF_A_REQUEST,
                STEPS_OF_A_REQUEST,
            ));
            feed(&shell, cx, turn);
        }
    }
    let lined = sessions.iter().filter(|session| {
        let place = bounds(cx, ids::line_on_home(session.id));
        place.is_some()
    });
    assert_eq!(lined.count() > 0, has_a_line);
    let home = updates(name, (&shell, &sessions), cx);
    within_budget(home.report(), "a home of talks with ten requests");
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_home_with_its_lines_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    as_opened(|| measures_home("line_home", true, cx));
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_home_without_its_lines_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    as_in_a_release(|| measures_home("no_line_home", false, cx));
}
