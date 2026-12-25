use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, GateStatus, SessionTask, TaskSession, TraceKind, TracePayload,
};
use ade_ui::Shell;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::{Frames, within_budget};
use crate::support::{feed, open, open_session, project, session, trace};

const PROJECTS: usize = 6;
const SESSIONS: usize = 60;
const EVENTS: usize = 2_000;
const TURNS: usize = 20;
const TRAVEL: usize = 26;

fn told(session: &TaskSession, at: usize) -> BusEvent {
    let event = match at % 4 {
        0 => trace(session, TraceKind::Message, "Next").with_payload(TracePayload::Text {
            text: format!("Step {at} of the work goes on"),
        }),
        _ => trace(session, TraceKind::FileEdit, "Edit").with_payload(TracePayload::FileEdit {
            path: format!("lib/part_{at}.dart"),
            diff: String::new(),
            added: 3,
            removed: 1,
        }),
    };
    BusEvent::Trace(Arc::new(event.finished()))
}

fn crowd(cx: &mut TestAppContext) -> (Entity<Shell>, Vec<TaskSession>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let projects: Vec<_> = (0..PROJECTS)
        .map(|at| project(&format!("project_{at}")))
        .collect();
    let of = [
        AgentStatus::Working,
        AgentStatus::NeedsYou,
        AgentStatus::ReadyForReview,
        AgentStatus::Idle,
    ];
    let sessions: Vec<TaskSession> = (0..SESSIONS)
        .map(|at| {
            let title = format!("Task {at} for the shared expenses of a long trip");
            let owner = &projects[at % PROJECTS];
            let mut session = session(owner, &title, of[at % of.len()]);
            session.gate_status = GateStatus::Passed;
            session.tasks = ["Read", "Write", "Test"].map(SessionTask::new).to_vec();
            session
        })
        .collect();
    let owners = projects
        .into_iter()
        .map(|it| BusEvent::Project(Arc::new(it)));
    let known = sessions
        .iter()
        .cloned()
        .map(Arc::new)
        .map(BusEvent::Session);
    feed(&shell, cx, owners.chain(known).collect());
    for session in &sessions {
        let prompt = trace(session, TraceKind::Prompt, "Begin").finished();
        let events = (0..EVENTS).map(|at| told(session, at));
        let events = std::iter::once(BusEvent::Trace(Arc::new(prompt))).chain(events);
        feed(&shell, cx, events.collect());
    }
    (shell, sessions, cx)
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn sixty_sessions_with_long_talks_stay_within_the_frame_budget(cx: &mut TestAppContext) {
    let (shell, sessions, cx) = crowd(cx);
    open_session(&shell, cx, sessions[0].id);
    let mut turned = Frames::new("rows_60_sessions_2000_events_one_changes_its_group");
    let mut travels = Frames::new("rows_60_sessions_2000_events_a_row_on_its_way");
    for turn in 0..TURNS {
        let mut moved = sessions[(turn % 12) * 4].clone();
        moved.agent_status = match turn / 12 % 2 {
            0 => AgentStatus::NeedsYou,
            _ => AgentStatus::Working,
        };
        moved.touch();
        moved.updated_at += chrono::Duration::milliseconds(i64::try_from(turn).unwrap() + 1);
        turned.frame(cx, |cx| {
            feed(&shell, cx, vec![BusEvent::Session(Arc::new(moved))]);
        });
        for _ in 0..TRAVEL {
            travels.frame(cx, |cx| cx.executor().advance_clock(super::TICK));
        }
    }
    turned.report();
    within_budget(travels.report(), "a row on its way among sixty sessions");
}
