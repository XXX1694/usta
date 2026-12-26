use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Line, TaskSession, TraceKind, TracePayload};
use ade_ui::Shell;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::{FRAMES, Frames, within_budget};
use crate::support::wakeups::pass;
use crate::support::{feed, open, project, session, trace};

const PROJECTS: usize = 12;
const EVENTS: usize = 2_000;
const UNTIL_HOME_HAS_ENTERED: usize = 90;
const STATUSES: [AgentStatus; 4] = [
    AgentStatus::Working,
    AgentStatus::NeedsYou,
    AgentStatus::ReadyForReview,
    AgentStatus::Idle,
];

pub(super) fn overview(
    cx: &mut TestAppContext,
) -> (Entity<Shell>, Vec<TaskSession>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let mut events = Vec::new();
    let mut sessions = Vec::new();
    for at in 0..PROJECTS {
        let owner = project(&format!("project_{at}"));
        sessions.extend(STATUSES.iter().enumerate().map(|(task, status)| {
            session(&owner, &format!("Task {task} of project {at}"), *status)
        }));
        events.push(BusEvent::Project(Arc::new(owner)));
    }
    let told = sessions.iter().cloned();
    events.extend(told.map(|session| BusEvent::Session(Arc::new(session))));
    feed(&shell, cx, events);
    pass(UNTIL_HOME_HAS_ENTERED, cx);
    (shell, sessions, cx)
}

fn talked(session: &TaskSession) -> Vec<BusEvent> {
    let prompt = trace(session, TraceKind::Prompt, "Begin").with_payload(TracePayload::Text {
        text: format!("Go on with {}", session.title),
    });
    let steps = (0..EVENTS).map(|at| match at % 4 {
        0 => trace(session, TraceKind::Message, "Next").with_payload(TracePayload::Text {
            text: format!("Step {at} of the work goes on"),
        }),
        _ => trace(session, TraceKind::FileEdit, "Edit").with_payload(TracePayload::FileEdit {
            path: format!("lib/part_{at}.dart"),
            diff: String::new(),
            added: 3,
            removed: 1,
        }),
    });
    let events = std::iter::once(prompt).chain(steps);
    events
        .map(|event| BusEvent::Trace(Arc::new(event.finished())))
        .collect()
}

pub(super) fn updates(
    name: &'static str,
    (shell, sessions): (&Entity<Shell>, &[TaskSession]),
    cx: &mut VisualTestContext,
) -> Frames {
    let mut home = Frames::new(name);
    for at in 0..FRAMES {
        let mut said = sessions[at % sessions.len()].clone();
        said.does(Line::recalled(format!("Editing file {at}")));
        said.touch();
        said.updated_at += chrono::Duration::milliseconds(i64::try_from(at).unwrap() + 1);
        home.frame(cx, |cx| {
            feed(shell, cx, vec![BusEvent::Session(Arc::new(said))])
        });
    }
    home
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_full_overview_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, sessions, cx) = overview(cx);
    let name = "overview_48_sessions_1_update_a_frame";
    let home = updates(name, (&shell, &sessions), cx);
    within_budget(home.report(), "the overview");
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn an_overview_of_long_talks_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, sessions, cx) = overview(cx);
    for session in &sessions {
        feed(&shell, cx, talked(session));
    }
    let name = "overview_48_sessions_2000_events_1_update_a_frame";
    let home = updates(name, (&shell, &sessions), cx);
    within_budget(home.report(), "the overview of long talks");
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn an_overview_with_every_row_built_for_a_screen_reader(cx: &mut TestAppContext) {
    let (shell, sessions, cx) = overview(cx);
    cx.simulate_accessibility_activation();
    let name = "overview_48_sessions_under_accessibility";
    updates(name, (&shell, &sessions), cx).report();
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn an_overview_where_nothing_changed_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, _, cx) = overview(cx);
    let mut home = Frames::new("overview_48_sessions_nothing_changed");
    for _ in 0..FRAMES {
        home.drawn_by_itself(cx, |cx| shell.update(cx, |_, cx| cx.notify()));
    }
    within_budget(home.report(), "the overview at rest");
}
