use std::sync::Arc;

use ade_core::{BusEvent, EventId, TaskSession, ToolStatus, TraceEvent, TraceKind, TracePayload};
use ade_ui::{Shell, ids};
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use crate::support::agent::settle;
use crate::support::pointer::bounds;
use crate::support::{feed, open, open_session, trace, world};

fn call(
    of: &TaskSession,
    tool: &str,
    input: Value,
    output: Option<&str>,
    status: ToolStatus,
) -> TraceEvent {
    let event = trace(of, TraceKind::ToolCall, tool).with_payload(TracePayload::Tool {
        tool: tool.to_owned(),
        input,
        output: output.map(str::to_owned),
        status,
    });
    let is_over = status != ToolStatus::Running;
    let began = event.started_at - TimeDelta::minutes(1);
    let ended = is_over.then(|| began + TimeDelta::milliseconds(1_240));
    event.with_timestamps(began, ended)
}

fn asks() -> TracePayload {
    TracePayload::Permission {
        request_id: "p1".to_owned(),
        tool: "Mail: send".to_owned(),
        detail: r#"{"to":"a"}"#.to_owned(),
        asked: None,
        decision: None,
        settled: None,
    }
}

fn show(
    events: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, mut told) = world();
    let events = events(&running).into_iter();
    told.extend(events.map(|event| BusEvent::Trace(Arc::new(event))));
    feed(&shell, cx, told);
    cx.simulate_resize(size(px(1440.), px(1600.)));
    open_session(&shell, cx, running.id);
    settle(cx);
    (shell, cx)
}

fn spoken(cx: &mut VisualTestContext, call: EventId) -> String {
    cx.update(|window, _| {
        let row = window.try_find(ids::timeline_row(call));
        row.and_then(|row| row.label().map(ToOwned::to_owned))
            .unwrap_or_default()
    })
}

fn opens(cx: &mut VisualTestContext, call: EventId) {
    cx.update(|window, cx| window.click(ids::timeline_row(call), cx));
    settle(cx);
}

#[gpui_kit::test]
fn a_call_alone_says_its_server_tool_state_and_time(cx: &mut TestAppContext) {
    let mut calls = Vec::new();
    let (_shell, cx) = show(
        |of| {
            let foreign = call(
                of,
                "github: search_issues",
                json!({ "query": "splits" }),
                Some("7"),
                ToolStatus::Completed,
            );
            let own = call(
                of,
                "usta: device_start",
                json!({ "device": "web" }),
                Some("No."),
                ToolStatus::Failed,
            );
            let runs = call(of, "docs: list", json!({}), None, ToolStatus::Running);
            calls.extend([foreign.id, own.id, runs.id]);
            let waits = call(
                of,
                "mail: send",
                json!({ "to": "a" }),
                None,
                ToolStatus::Running,
            );
            calls.push(waits.id);
            let card = trace(of, TraceKind::Permission, "Asks").with_payload(asks());
            let say = |text| trace(of, TraceKind::Message, text).finished();
            vec![
                foreign,
                say("one"),
                own,
                say("two"),
                runs,
                say("three"),
                waits,
                card,
            ]
        },
        cx,
    );
    let told: Vec<String> = calls.iter().map(|id| spoken(cx, *id)).collect();
    assert_eq!(
        told,
        [
            "MCP · github: search_issues · done · 1.2s GitHub: search issues splits",
            "MCP · usta: device_start · error · 1.2s Start a web page No.",
            "MCP · docs: list · running Docs: list",
            "MCP · mail: send · waits for your permission Mail: send",
        ]
    );
    for id in &calls {
        assert!(bounds(cx, ids::call_state(*id)).is_some());
        opens(cx, *id);
        assert!(bounds(cx, ids::timeline_detail(*id)).is_some());
    }
}

#[gpui_kit::test]
fn a_long_call_opens_cut_and_is_shown_whole_when_asked(cx: &mut TestAppContext) {
    let long: Vec<String> = (0..120).map(|at| format!("line {at}")).collect();
    let mut id = None;
    let (_shell, cx) = show(
        |of| {
            let input = json!({ "text": "short" });
            let long = Some(long.join("\n"));
            let event = call(
                of,
                "docs: read",
                input,
                long.as_deref(),
                ToolStatus::Completed,
            );
            id = Some(event.id);
            vec![event]
        },
        cx,
    );
    let id = id.unwrap();
    opens(cx, id);
    let tall = |cx: &mut VisualTestContext| {
        let detail = bounds(cx, ids::timeline_detail(id));
        detail.unwrap().size.height
    };
    let cut = tall(cx);
    cx.update(|window, cx| window.click(ids::call_whole(id), cx));
    settle(cx);
    assert!(tall(cx) > cut * 3., "{:?} after {cut:?}", tall(cx));
}
