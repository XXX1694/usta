#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{BusEvent, EventId, TraceKind, TracePayload};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, ScrollDelta, TestAppContext, VisualTestContext, point, px, size};
use support::agent::settle;
use support::pointer::bounds;
use support::{feed, frame, open, open_session, trace, world};

fn asked<'a>(
    text: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<Shell>, EventId, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, mut events) = world();
    let prompt = trace(&running, TraceKind::Prompt, "Look at this")
        .with_payload(TracePayload::Text {
            text: text.to_owned(),
        })
        .finished();
    let id = prompt.id;
    events.push(BusEvent::Trace(Arc::new(prompt)));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, running.id);
    settle(cx);
    (shell, id, cx)
}

fn log(lines: usize) -> String {
    (0..lines)
        .map(|at| format!("2026-12-22 10:00:{at} INFO the server answered request {at}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn height(cx: &mut VisualTestContext, id: EventId) -> f32 {
    f32::from(bounds(cx, ids::prompt(id)).unwrap().size.height)
}

#[gpui_kit::test]
fn a_short_prompt_is_shown_whole(cx: &mut TestAppContext) {
    let (_, id, cx) = asked(&log(10), cx);
    assert!(bounds(cx, ids::prompt_more(id)).is_none());
    assert!(height(cx, id) > 240.);
}

#[gpui_kit::test]
fn a_long_prompt_folds_and_shows_all_on_request(cx: &mut TestAppContext) {
    let (_, id, cx) = asked(&log(30), cx);
    let folded = height(cx, id);
    assert!(folded < 420., "{folded}");
    cx.update(|window, cx| window.click(ids::prompt_more(id), cx));
    settle(cx);
    assert!(height(cx, id) > 30. * 24., "{}", height(cx, id));
    cx.update(|window, cx| {
        window.scroll(
            ids::SESSION_TIMELINE,
            ScrollDelta::Pixels(point(px(0.), px(-2_000.))),
            cx,
        );
    });
    settle(cx);
    cx.update(|window, cx| window.click(ids::prompt_more(id), cx));
    settle(cx);
    assert_eq!(height(cx, id), folded);
}

#[gpui_kit::test]
fn one_endless_line_folds_too(cx: &mut TestAppContext) {
    let (_, id, cx) = asked(&"word ".repeat(2_000), cx);
    let shown = height(cx, id);
    assert!(shown < 480., "{shown}");
    assert!(bounds(cx, ids::prompt_more(id)).is_some());
}

#[gpui_kit::test]
fn a_huge_paste_opens_in_a_page_of_its_own(cx: &mut TestAppContext) {
    let (_, id, cx) = asked(&log(3_000), cx);
    cx.update(|window, cx| window.click(ids::prompt_more(id), cx));
    settle(cx);
    let page = bounds(cx, ids::prompt_page(id)).expect("a page that scrolls");
    assert!(page.size.height <= px(500.));
    assert!(height(cx, id) < 620.);
}

fn frame_cost(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Duration {
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    (0..12)
        .map(|_| {
            view.update(cx, |_, cx| cx.notify());
            let began = Instant::now();
            cx.update(|window, cx| window.render_frame(cx));
            began.elapsed()
        })
        .min()
        .unwrap()
}

#[gpui_kit::test]
fn a_huge_paste_costs_no_more_to_draw_than_a_line(cx: &mut TestAppContext) {
    let least = {
        let (short, _, cx) = asked("Look at this", cx);
        frame_cost(&short, cx)
    };
    let (long, id, cx) = asked(&log(3_000), cx);
    let folded = frame_cost(&long, cx);
    cx.update(|window, cx| window.click(ids::prompt_more(id), cx));
    settle(cx);
    let open = frame_cost(&long, cx);
    frame(cx);
    assert!(folded < least * 4, "folded {folded:?} against {least:?}");
    assert!(open < least * 4, "open {open:?} against {least:?}");
}
