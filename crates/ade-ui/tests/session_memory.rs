#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, PermissionDecision, TraceKind, TracePayload};
use gpui_kit::TestAppContext;

use support::agent::{ready, settle};
use support::{feed, open, open_session, trace, use_fake_agent, world};

const HALF_A_MINUTE: Duration = Duration::from_secs(31);

#[gpui_kit::test]
fn a_card_answered_out_of_sight_is_let_go(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, other, mut events) = world();
    let mut card =
        trace(&running, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "rm -r build".to_owned(),
            asked: None,
            decision: None,
        });
    events.push(BusEvent::Trace(Arc::new(card.clone())));
    feed(&shell, cx, events);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    open_session(&shell, cx, running.id);
    assert_eq!(view.read_with(cx, |view, _| view.waiting_cards()), 1);

    open_session(&shell, cx, other.id);
    assert_eq!(
        view.read_with(cx, |view, _| view.waiting_cards()),
        1,
        "what was written on the card stays while it waits"
    );
    if let TracePayload::Permission { decision, .. } = &mut card.payload {
        *decision = Some(PermissionDecision::Deny);
    }
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    assert_eq!(view.read_with(cx, |view, _| view.waiting_cards()), 0);
}

#[gpui_kit::test]
fn the_clock_of_a_goal_stops_with_its_session(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (_, id) = ready(&shell, folder.path(), cx);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    view.update(cx, |view, cx| {
        view.run_command("/goal make the tests pass", cx)
    });
    settle(cx);
    assert!(view.read_with(cx, |view, _| view.shown_goal().is_some()));

    feed(&shell, cx, vec![BusEvent::SessionDeleted(id)]);
    cx.executor().advance_clock(HALF_A_MINUTE);
    settle(cx);

    let ticks = Rc::new(Cell::new(0));
    let counted = ticks.clone();
    let _watching =
        cx.update(|_, cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
    for _ in 0..3 {
        cx.executor().advance_clock(HALF_A_MINUTE);
        cx.run_until_parked();
    }
    assert_eq!(ticks.get(), 0);
}
