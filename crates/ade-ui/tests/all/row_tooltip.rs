use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use crate::support::{feed, frame, open, project, session};

const UNTIL_A_TOOLTIP_SHOWS: Duration = Duration::from_secs(2);

fn tooltip_says(cx: &mut VisualTestContext) -> Vec<String> {
    frame(cx);
    let told = ElementId::from(ids::SESSION_TOLD);
    cx.update(|window, _| {
        let said = texts(window).into_iter();
        let said = said.filter(|text| text.path().contains(&told));
        said.map(|text| text.text().to_owned()).collect()
    })
}

fn points_at_until_told(cx: &mut VisualTestContext, row: ElementId) {
    cx.update(|window, cx| window.hover(row, cx));
    frame(cx);
    cx.executor().advance_clock(UNTIL_A_TOOLTIP_SHOWS);
    cx.run_until_parked();
}

fn rested(of: &TaskSession) -> BusEvent {
    let mut rested = of.clone();
    rested.agent_status = AgentStatus::Idle;
    rested.touch();
    BusEvent::Session(Arc::new(rested))
}

#[gpui_kit::test]
fn the_tooltip_of_a_pill_says_what_its_session_says_now(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor");
    let working = session(&harbor, "Face ID", AgentStatus::Working).with_tasks(Vec::new());
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(working.clone())),
    ];
    feed(&shell, cx, known);

    points_at_until_told(cx, ids::pill(working.id));
    assert_eq!(tooltip_says(cx), ["Thinking"]);

    feed(&shell, cx, vec![rested(&working)]);
    assert_eq!(tooltip_says(cx), ["Finished"], "the pointer did not move");
}

#[gpui_kit::test]
fn the_tooltip_of_a_pinned_pill_says_it_is_pinned(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor");
    let working = session(&harbor, "Face ID", AgentStatus::Working).with_tasks(Vec::new());
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(working.clone())),
    ];
    feed(&shell, cx, known);
    crate::support::cockpit(&shell, cx).update(cx, |cockpit, cx| {
        cockpit.toggle_pin(working.id, cx);
    });

    points_at_until_told(cx, ids::pill(working.id));
    let said = tooltip_says(cx);
    assert!(
        said.iter().any(|line| line == "Pinned"),
        "a pinned pill says so: {said:?}"
    );
}

fn reads(of: &TaskSession, file: &str) -> BusEvent {
    let mut reading = of.clone();
    reading.does(format!("Reading {file}"));
    reading.touch();
    BusEvent::Session(Arc::new(reading))
}

#[gpui_kit::test]
fn the_tooltip_of_a_row_on_home_says_what_the_row_says_now(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor");
    let working = session(&harbor, "Face ID", AgentStatus::Working).with_tasks(Vec::new());
    let known = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(working.clone())),
        reads(&working, "token.rs"),
    ];
    feed(&shell, cx, known);

    points_at_until_told(cx, ids::home_card(working.id));
    assert_eq!(tooltip_says(cx), ["Reading token.rs"]);

    feed(&shell, cx, vec![reads(&working, "keys.rs")]);
    assert_eq!(
        tooltip_says(cx),
        ["Reading keys.rs"],
        "the pointer did not move"
    );
}
