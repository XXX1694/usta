use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, EventBus, EventId, TaskSession, TraceEvent, TraceKind, TracePayload};
use ade_ui::toasts::{self, Toast};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Bounds, Entity, Pixels, Point, ScrollDelta, TestAppContext, VisualTestContext, point, px, size,
};

use crate::support::pointer::{bounds, click_on, shared_spot};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{
    asked_with_a_rule, command_said, feed, frame, open, open_session, trace, world,
};

const MENU: &str = "popup-menu";

fn note(running: &TaskSession, at: usize) -> TraceEvent {
    trace(running, TraceKind::Message, &format!("note {at}")).finished()
}

fn sent(events: impl IntoIterator<Item = TraceEvent>) -> Vec<BusEvent> {
    events
        .into_iter()
        .map(|event| BusEvent::Trace(Arc::new(event)))
        .collect()
}

fn request(running: &TaskSession) -> TraceEvent {
    trace(running, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "npm run build".to_owned(),
        asked: Some(asked_with_a_rule("npm run build")),
        decision: None,
        settled: None,
    })
}

fn settled(cx: &mut VisualTestContext) {
    frame(cx);
    cx.executor().advance_clock(Duration::from_millis(400));
    frame(cx);
}

fn complain(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        toasts::push(
            Toast::error("something went wrong").title("Hooks"),
            window,
            cx,
        );
    });
    settled(cx);
}

fn long_feed(cx: &mut TestAppContext) -> (Entity<Shell>, Vec<EventId>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, mut events) = world();
    let mut rows = Vec::new();
    for at in 0..60 {
        let ran = command_said(&running, &format!("ls {at}"), "a\nb");
        rows.push(ran.id);
        events.extend(sent([note(&running, at), ran]));
    }
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1000.), px(700.)));
    open_session(&shell, cx, running.id);
    settled(cx);
    (shell, rows, cx)
}

fn is_open(shell: &Entity<Shell>, row: EventId, cx: &mut VisualTestContext) -> bool {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).is_expanded(row))
}

fn answer_under_a_toast(action: &'static str, wide: f32, high: f32, cx: &mut TestAppContext) {
    let bus = EventBus::new(256);
    let mut replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let ask = request(&running);
    let id = ask.id;
    events.extend(sent((0..30).map(|at| note(&running, at))));
    events.extend(sent([ask]));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(wide), px(high)));
    open_session(&shell, cx, running.id);
    complain(cx);
    for turn in 0..60 {
        let toast = bounds(cx, ids::toast(1)).unwrap();
        let covered = bounds(cx, ids::permission_action(id, action))
            .and_then(|button| shared_spot(toast, button));
        if let Some(spot) = covered {
            click_on(cx, spot);
            assert!(
                replies.try_recv().is_none(),
                "a click on a toast answered the request"
            );
            pass(UNTIL_IT_STANDS, cx);
            assert!(replies.try_recv().is_none(), "nor while it leaves");
            assert!(
                bounds(cx, ids::toast(1)).is_none(),
                "the toast took the click"
            );
            return;
        }
        feed(&shell, cx, sent([note(&running, 100 + turn)]));
        settled(cx);
    }
    panic!("{action} never came under the toast");
}

#[gpui_kit::test]
fn a_toast_over_allow_keeps_the_click(cx: &mut TestAppContext) {
    answer_under_a_toast("allow", 1000., 700., cx);
}

#[gpui_kit::test]
fn a_toast_over_allow_always_keeps_the_click(cx: &mut TestAppContext) {
    answer_under_a_toast("always", 880., 640., cx);
}

fn scroll_up(by: f32, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
        window.scroll(ids::SESSION_TIMELINE, delta, cx);
    });
    settled(cx);
}

fn row_below(
    layer: Bounds<Pixels>,
    rows: &[EventId],
    cx: &mut VisualTestContext,
) -> (EventId, Point<Pixels>) {
    for _ in 0..40 {
        let covered = rows.iter().find_map(|row| {
            let below = bounds(cx, ids::timeline_row(*row))?;
            Some((*row, shared_spot(layer, below)?))
        });
        if let Some(covered) = covered {
            return covered;
        }
        scroll_up(3., cx);
    }
    panic!("no row came under the layer");
}

#[gpui_kit::test]
fn a_toast_over_the_feed_keeps_the_click(cx: &mut TestAppContext) {
    let (shell, rows, cx) = long_feed(cx);
    complain(cx);
    let toast = bounds(cx, ids::toast(1)).unwrap();
    let (row, spot) = row_below(toast, &rows, cx);
    click_on(cx, spot);
    assert!(!is_open(&shell, row, cx));
}

fn command_list(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("/", cx);
    });
    frame(cx);
    bounds(cx, ids::SLASH_LIST).unwrap()
}

#[gpui_kit::test]
fn the_command_list_keeps_the_click(cx: &mut TestAppContext) {
    let (shell, rows, cx) = long_feed(cx);
    let list = command_list(cx);
    let (row, spot) = row_below(list, &rows, cx);
    click_on(cx, spot);
    assert!(!is_open(&shell, row, cx));
}

#[gpui_kit::test]
fn the_jump_button_keeps_the_click(cx: &mut TestAppContext) {
    let (shell, rows, cx) = long_feed(cx);
    scroll_up(200., cx);
    let jump = bounds(cx, ids::JUMP_TO_LATEST).expect("the feed is scrolled away");
    let middle = Bounds::centered_at(jump.center(), size(px(6.), px(6.)));
    let (row, spot) = row_below(middle, &rows, cx);
    click_on(cx, spot);
    assert!(!is_open(&shell, row, cx));
    assert!(bounds(cx, ids::JUMP_TO_LATEST).is_none());
}

#[gpui_kit::test]
fn a_click_that_closes_a_session_menu_answers_nothing(cx: &mut TestAppContext) {
    let bus = EventBus::new(256);
    let mut replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let ask = request(&running);
    let allow = ids::permission_action(ask.id, "allow");
    events.extend(sent([ask]));
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, running.id);
    cx.update(|window, cx| window.right_click(ids::sidebar_session(running.id), cx));
    settled(cx);
    assert!(bounds(cx, MENU).is_some());
    let spot = bounds(cx, allow).unwrap().center();
    click_on(cx, spot);
    settled(cx);
    assert!(bounds(cx, MENU).is_none());
    assert!(replies.try_recv().is_none());
}

#[gpui_kit::test]
fn closing_a_toast_does_not_open_what_it_is_about(cx: &mut TestAppContext) {
    let (_, _, cx) = long_feed(cx);
    let opened = Rc::new(Cell::new(false));
    let seen = opened.clone();
    cx.update(|window, cx| {
        let toast = Toast::error("checks failed").on_click(move |_, _| seen.set(true));
        toasts::push(toast, window, cx);
    });
    settled(cx);
    cx.update(|window, cx| window.click(ids::toast_close(1), cx));
    settled(cx);
    assert!(bounds(cx, ids::toast(1)).is_none());
    assert!(!opened.get());
}
