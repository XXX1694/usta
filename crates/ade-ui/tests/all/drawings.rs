use std::sync::Arc;
use std::time::Duration;

use crate::support::agent::settle;
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{live_for, pass, watch};
use crate::support::{feed, frame, open, open_session, project, session, trace, world};
use ade_core::{
    AgentStatus, BusEvent, EventId, Scene, SessionId, TaskSession, TraceEvent, TraceKind,
    TracePayload,
};
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::snapshots;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Modifiers, Role, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

const PARTS: [&str; 4] = ["Phone", "API", "Queue", "Database"];

fn flow(title: &str, parts: &[&str]) -> Value {
    let nodes: Vec<Value> = parts.iter().map(|name| json!({ "name": name })).collect();
    let edges: Vec<Value> = (1..parts.len())
        .map(|to| json!({ "from": to - 1, "to": to }))
        .collect();
    json!({
        "title": title, "says": "What goes where.",
        "body": { "is": "diagram", "nodes": nodes, "edges": edges },
    })
}

pub(crate) fn drawing(of: SessionId, key: &str, value: Value) -> TraceEvent {
    let title = value["title"].as_str().unwrap_or_default().to_owned();
    TraceEvent::new(
        of,
        ade_core::Stage::Direct,
        "usta",
        TraceKind::Drawing,
        title,
    )
    .with_id(EventId::derived(of, key))
    .with_payload(TracePayload::Drawing {
        key: key.to_owned(),
        drawing: value,
    })
    .finished()
}

fn says(of: &TaskSession, text: &str) -> TraceEvent {
    trace(of, TraceKind::Message, "said")
        .with_payload(TracePayload::Text {
            text: text.to_owned(),
        })
        .finished()
}

pub(crate) fn show(
    events: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> (Entity<Shell>, TaskSession, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let (_, running, _, mut told) = world();
    let events = events(&running).into_iter().map(Arc::new);
    told.extend(events.map(BusEvent::Trace));
    feed(&shell, cx, told);
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, running.id);
    settle(cx);
    (shell, running, cx)
}

pub(crate) fn later(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    frame(cx);
}

fn pictures(cx: &mut VisualTestContext) -> Vec<String> {
    settle(cx);
    cx.update(|window, _| {
        snapshots(window)
            .into_iter()
            .filter(|found| found.role() == Some(Role::Image))
            .filter_map(|found| found.label().map(|label| label.to_string()))
            .filter(|label| label.contains('→') || label.contains(": "))
            .collect()
    })
}

pub(crate) fn is_large(cx: &mut VisualTestContext) -> bool {
    settle(cx);
    cx.update(|window, _| window.try_find(ids::LARGE).is_some())
}

#[gpui_kit::test]
fn a_drawing_stands_in_the_chat_and_says_what_it_shows(cx: &mut TestAppContext) {
    let (_, running, cx) = show(
        |of| {
            let plan = drawing(of.id, "plan", flow("How it works", &PARTS));
            vec![says(of, "Here:"), plan]
        },
        cx,
    );
    later(cx, 900);
    let key = EventId::derived(running.id, "plan");
    let shown = bounds(cx, ids::drawing(key)).unwrap();
    assert!(shown.size.height > px(60.) && shown.size.width <= px(600.));
    let told = pictures(cx);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("How it works. What goes where. Phone → API"));
}

#[gpui_kit::test]
fn the_same_name_changes_the_drawing_and_leaves_a_line_that_leads_to_it(cx: &mut TestAppContext) {
    let (shell, running, cx) = show(
        |of| {
            let mut events = vec![drawing(of.id, "plan", flow("Plan", &PARTS[..2]))];
            events.extend((0..40).map(|at| says(of, &format!("note {at}"))));
            events
        },
        cx,
    );
    let rows = |shell: &Entity<Shell>, cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| shell.session().read(cx).row_count())
    };
    let before = rows(&shell, cx);
    let key = EventId::derived(running.id, "plan");
    let changed = drawing(running.id, "plan", flow("Plan", &PARTS));
    let line = TraceEvent::new(
        running.id,
        ade_core::Stage::Direct,
        "usta",
        TraceKind::Drawing,
        "Plan",
    )
    .with_payload(TracePayload::Redrawn { drawing: key })
    .finished();
    let row = ids::timeline_row(line.id);
    feed(
        &shell,
        cx,
        [changed, line]
            .map(|event| BusEvent::Trace(Arc::new(event)))
            .into(),
    );
    settle(cx);
    assert_eq!(rows(&shell, cx), before + 1);
    assert!(bounds(cx, ids::drawing(key)).is_none());

    let at = bounds(cx, row).unwrap().center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
    let feed_top = bounds(cx, ids::SESSION_TIMELINE).unwrap().top();
    let shown = bounds(cx, ids::drawing(key)).unwrap();
    assert!((shown.top() - feed_top).abs() < px(60.));
    assert!(pictures(cx)[0].contains("Queue → Database"));
}

#[gpui_kit::test]
fn a_click_and_enter_open_it_large_and_escape_closes_it(cx: &mut TestAppContext) {
    let (_, running, cx) = show(|of| vec![drawing(of.id, "plan", flow("Plan", &PARTS))], cx);
    later(cx, 900);
    let key = EventId::derived(running.id, "plan");
    let shown = bounds(cx, ids::drawing(key)).unwrap();
    let at = point(shown.right() - px(12.), shown.bottom() - px(6.));
    cx.simulate_click(at, Modifiers::default());
    assert!(is_large(cx));
    press(cx, "escape");
    later(cx, 400);
    assert!(!is_large(cx));

    press(cx, "cmd-l");
    for _ in 0..12 {
        if has_focus(cx, ids::FEED_KEYS) {
            break;
        }
        press(cx, "shift-tab");
    }
    settle(cx);
    press(cx, "enter");
    assert!(is_large(cx));
}

#[gpui_kit::test]
fn a_mermaid_block_is_drawn_and_an_unknown_one_stays_code(cx: &mut TestAppContext) {
    let (_, _, cx) = show(
        |of| {
            vec![
                says(
                    of,
                    "Look:\n\n```mermaid\nflowchart LR\n  A[Launch] --> B[First frame]\n```\n\nThat is all.",
                ),
                says(of, "```mermaid\ngantt\n  title Plan\n```"),
                says(
                    of,
                    "```svg\n<svg viewBox=\"0 0 90 40\"><rect width=\"80\" height=\"30\"/></svg>\n```",
                ),
            ]
        },
        cx,
    );
    later(cx, 900);
    let told = pictures(cx);
    assert_eq!(told, ["Launch → First frame"]);
    let texts = cx.update(|window, _| {
        snapshots(window)
            .into_iter()
            .filter_map(|found| found.label().map(|label| label.to_string()))
            .collect::<Vec<_>>()
    });
    assert!(
        !texts.iter().any(|text| text.contains("viewBox")),
        "{texts:?}"
    );
}

#[gpui_kit::test]
fn drawings_out_of_sight_are_not_laid_out(cx: &mut TestAppContext) {
    let (shell, _, cx) = show(
        |of| {
            (0..100)
                .map(|at| {
                    drawing(
                        of.id,
                        &format!("plan-{at}"),
                        flow(&format!("Plan {at}"), &PARTS),
                    )
                })
                .collect()
        },
        cx,
    );
    let known = shell.read_with(cx, |shell, cx| shell.session().read(cx).figures_kept());
    assert!((1..30).contains(&known), "{known} drawings were laid out");
}

#[gpui_kit::test]
fn a_drawing_that_cannot_be_read_says_so(cx: &mut TestAppContext) {
    let (_, running, cx) = show(
        |of| {
            vec![drawing(
                of.id,
                "old",
                json!({ "title": "Old", "body": { "is": "hologram" } }),
            )]
        },
        cx,
    );
    let key = EventId::derived(running.id, "old");
    assert!(bounds(cx, ids::drawing(key)).is_none());
    assert!(bounds(cx, ids::timeline_event(key)).is_some());
}

pub(crate) fn kept_by_an_older_usta() -> Value {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" height=\"40\" \
               viewBox=\"0 0 90 40\" fill=\"#ededed\" fill=\"#9b9b9b\"><rect width=\"80\" \
               height=\"30\"/></svg>";
    json!({
        "title": "Night", "says": "How the night goes.",
        "body": { "is": "picture", "svg": svg, "width": 90.0, "height": 40.0 },
    })
}

pub(crate) fn label_of(cx: &mut VisualTestContext, id: gpui_kit::ElementId) -> Option<String> {
    settle(cx);
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(|label| label.to_string())
    })
}

#[gpui_kit::test]
fn a_picture_the_renderer_refuses_says_so_in_its_place(cx: &mut TestAppContext) {
    let (_, running, cx) = show(
        |of| vec![drawing(of.id, "night", kept_by_an_older_usta())],
        cx,
    );
    later(cx, 900);
    let plate = ids::drawing(EventId::derived(running.id, "night"));
    let line = ids::drawn(&plate, ids::NOT_DRAWN);
    let why = ids::drawn(&plate, ids::NOT_DRAWN_WHY);
    assert_eq!(
        label_of(cx, line.clone()),
        Some(ade_words::window::picture_not_drawn().to_string())
    );
    assert_eq!(label_of(cx, why.clone()), None);
    let whole = bounds(cx, plate.clone()).unwrap();
    assert!(whole.size.height < px(120.), "{whole:?}");

    cx.update(|window, cx| window.click(ids::drawn(&plate, ids::NOT_DRAWN_DETAILS), cx));
    let told = label_of(cx, why.clone()).unwrap();
    assert!(
        told.contains("'fill'") && told.contains("already defined"),
        "{told}"
    );

    let said = bounds(cx, line).unwrap();
    cx.simulate_click(said.center(), Modifiers::default());
    assert!(!is_large(cx));
    cx.update(|window, cx| window.click(ids::drawn(&plate, ids::NOT_DRAWN_DETAILS), cx));
    assert_eq!(label_of(cx, why), None);
}

#[gpui_kit::test]
fn every_drawing_of_the_demo_can_be_read(cx: &mut TestAppContext) {
    let staged = Scene::Drawings.set();
    let drawings: Vec<Value> = staged
        .events
        .iter()
        .filter_map(|event| match event {
            BusEvent::Trace(event) => match &event.payload {
                TracePayload::Drawing { drawing, .. } => Some(drawing.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(drawings.len(), 4);
    let (_, _, cx) = show(
        |of| {
            let told = drawings.into_iter().enumerate();
            told.map(|(at, value)| drawing(of.id, &format!("demo-{at}"), value))
                .collect()
        },
        cx,
    );
    later(cx, 900);
    assert!(!pictures(cx).is_empty());
}

#[gpui_kit::test]
fn a_drawing_asks_for_frames_while_it_arrives_and_never_afterwards(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let harbor = project("harbor_app");
    let rests = session(&harbor, "How it works", AgentStatus::Idle);
    let of = rests.id;
    let known = [
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(rests)),
    ];
    feed(&shell, cx, known.into());
    cx.simulate_resize(size(px(1440.), px(900.)));
    open_session(&shell, cx, of);
    settle(cx);
    pass(90, cx);
    assert_eq!(pass(30, cx), 0, "the chat was not at rest before");
    let plan = drawing(of, "plan", flow("How it works", &PARTS));
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(plan))]);
    let plate = ids::drawing(EventId::derived(of, "plan"));
    assert!(pass(30, cx) >= 28, "the lines did not draw themselves");
    pass(60, cx);
    assert!(bounds(cx, plate).is_some());
    let woke = watch(&shell, cx);
    assert_eq!(pass(120, cx), 0, "a finished drawing asks for frames");
    live_for(Duration::from_secs(2), cx);
    assert_eq!(woke.count(), 0, "a finished drawing wakes the window");
}
