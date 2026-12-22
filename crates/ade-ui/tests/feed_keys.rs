#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{BusEvent, EventId, TaskSession, ToolStatus, TraceEvent, TraceKind, TracePayload};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Focusable as _, TestAppContext, VisualTestContext, px, size};
use serde_json::json;
use support::agent::{settle, written};
use support::keys::{bind, has_focus, press};
use support::pointer::bounds;
use support::{command_said, feed, open, open_session, trace, world};

fn show(
    events: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let (_, running, _, mut told) = world();
    told.extend(
        events(&running)
            .into_iter()
            .map(|event| BusEvent::Trace(Arc::new(event))),
    );
    feed(&shell, cx, told);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, running.id);
    settle(cx);
    (shell, cx)
}

fn note(of: &TaskSession, at: usize) -> TraceEvent {
    trace(of, TraceKind::Message, &format!("note {at}")).finished()
}

fn launch(of: &TaskSession, task: &str) -> TraceEvent {
    trace(of, TraceKind::Subagent, task)
        .with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "description": task, "subagent_type": "Explore" }),
            output: Some(r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#.to_owned()),
            status: ToolStatus::Completed,
        })
        .finished()
}

fn is_open(shell: &Entity<Shell>, key: EventId, cx: &mut VisualTestContext) -> bool {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).is_expanded(key))
}

fn here(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<EventId> {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).feed_stop())
}

fn into_the_feed(cx: &mut VisualTestContext) {
    press(cx, "cmd-l");
    for _ in 0..12 {
        if has_focus(cx, ids::FEED_KEYS) {
            settle(cx);
            return;
        }
        press(cx, "shift-tab");
    }
    panic!("Shift+Tab never reached the feed");
}

fn in_sight(cx: &mut VisualTestContext, id: gpui_kit::ElementId) -> bool {
    settle(cx);
    settle(cx);
    let feed = bounds(cx, ids::SESSION_TIMELINE).unwrap();
    bounds(cx, id).is_some_and(|row| row.top() >= feed.top() && row.bottom() <= feed.bottom())
}

#[gpui_kit::test]
fn arrows_walk_the_rows_that_open_and_enter_opens_them(cx: &mut TestAppContext) {
    let mut rows = Vec::new();
    let (shell, cx) = show(
        |of| {
            let mut events = Vec::new();
            for at in 0..4 {
                let ran = command_said(of, &format!("ls {at}"), "a\nb");
                rows.push(ran.id);
                events.extend([note(of, at), ran]);
            }
            events
        },
        cx,
    );
    into_the_feed(cx);
    assert_eq!(here(&shell, cx), Some(rows[3]), "it begins at the last row");
    press(cx, "up");
    press(cx, "up");
    assert_eq!(here(&shell, cx), Some(rows[1]));
    press(cx, "enter");
    assert!(is_open(&shell, rows[1], cx));
    press(cx, "left");
    assert!(!is_open(&shell, rows[1], cx));
    press(cx, "right");
    assert!(is_open(&shell, rows[1], cx));
    press(cx, "home");
    assert_eq!(here(&shell, cx), Some(rows[0]));
    press(cx, "escape");
    cx.update(|window, cx| window.input("hello", cx));
    assert_eq!(written(&shell, cx), "hello");
}

#[gpui_kit::test]
fn a_block_of_a_subagent_opens_and_its_steps_follow(cx: &mut TestAppContext) {
    let (mut block, mut step) = (None, None);
    let (shell, cx) = show(
        |of| {
            let sent = launch(of, "Look around");
            let mut ran = command_said(of, "ls", "a\nb").with_parent(sent.id);
            ran.agent = "Explore".to_owned();
            block = Some(sent.id);
            step = Some(ran.id);
            vec![note(of, 0), sent, ran]
        },
        cx,
    );
    let (block, step) = (block.unwrap(), step.unwrap());
    into_the_feed(cx);
    assert_eq!(here(&shell, cx), Some(block));
    press(cx, "enter");
    settle(cx);
    assert!(bounds(cx, ids::subagent_steps(block)).is_some());
    press(cx, "down");
    assert_eq!(here(&shell, cx), Some(step));
    press(cx, "enter");
    assert!(is_open(&shell, step, cx));
    press(cx, "left");
    press(cx, "left");
    assert_eq!(here(&shell, cx), Some(block), "back to whose step it is");
    press(cx, "left");
    assert!(!is_open(&shell, block, cx));
}

#[gpui_kit::test]
fn the_feed_is_one_stop_and_keeps_the_row_in_sight(cx: &mut TestAppContext) {
    let mut rows = Vec::new();
    let (shell, cx) = show(
        |of| {
            let mut events = Vec::new();
            for at in 0..80 {
                let ran = command_said(of, &format!("ls {at}"), "a\nb");
                rows.push(ran.id);
                events.extend([note(of, at), ran]);
            }
            events
        },
        cx,
    );
    into_the_feed(cx);
    for _ in 0..40 {
        press(cx, "up");
    }
    assert_eq!(here(&shell, cx), Some(rows[39]));
    assert!(in_sight(cx, ids::timeline_row(rows[39])));
    press(cx, "home");
    assert!(in_sight(cx, ids::timeline_row(rows[0])));
    press(cx, "end");
    assert!(in_sight(cx, ids::timeline_row(rows[79])));
    press(cx, "tab");
    assert!(!has_focus(cx, ids::FEED_KEYS));
    for _ in 0..4 {
        press(cx, "tab");
    }
    let composer = shell.read_with(cx, |shell, cx| shell.session().read(cx).composer().clone());
    press(cx, "cmd-l");
    cx.update(|window, cx| assert!(composer.read(cx).focus_handle(cx).is_focused(window)));
}

#[gpui_kit::test]
fn a_feed_without_rows_scrolls_with_the_arrows(cx: &mut TestAppContext) {
    let mut first = None;
    let (shell, cx) = show(
        |of| {
            let notes: Vec<_> = (0..80).map(|at| note(of, at)).collect();
            first = Some(notes[0].id);
            notes
        },
        cx,
    );
    into_the_feed(cx);
    assert_eq!(here(&shell, cx), None);
    press(cx, "pageup");
    settle(cx);
    assert!(bounds(cx, ids::JUMP_TO_LATEST).is_some());
    press(cx, "home");
    assert!(in_sight(cx, ids::timeline_event(first.unwrap())));
    press(cx, "end");
    settle(cx);
    assert!(bounds(cx, ids::JUMP_TO_LATEST).is_none());
}

#[gpui_kit::test]
fn the_tasks_fold_from_the_keyboard(cx: &mut TestAppContext) {
    let (_, cx) = show(|of| vec![note(of, 0)], cx);
    assert!(bounds(cx, ids::TASKS_LIST).is_some());
    into_the_feed(cx);
    press(cx, "shift-tab");
    press(cx, "enter");
    assert!(bounds(cx, ids::TASKS_LIST).is_none());
    press(cx, "enter");
    assert!(bounds(cx, ids::TASKS_LIST).is_some());
}

#[gpui_kit::test]
fn a_click_in_the_feed_leaves_the_keyboard_in_the_message_box(cx: &mut TestAppContext) {
    let mut row = None;
    let (shell, cx) = show(
        |of| {
            let ran = command_said(of, "ls", "a\nb");
            row = Some(ran.id);
            vec![note(of, 0), ran]
        },
        cx,
    );
    press(cx, "cmd-l");
    cx.update(|window, cx| {
        window.click(ids::timeline_row(row.unwrap()), cx);
        window.click(ids::TASKS_TOGGLE, cx);
        window.input("still here", cx);
    });
    assert_eq!(written(&shell, cx), "still here");
}
