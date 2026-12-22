#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Project, SessionId, Stage, Surface, TaskSession, TimelineChange,
    TraceEvent, TraceKind, TracePayload,
};
use ade_ui::cockpit::{Change, CockpitState, GroupKey, sidebar_groups};
use chrono::{DateTime, Utc};

fn apply(state: &mut CockpitState, event: BusEvent) -> Vec<Change> {
    let mut changes = Vec::new();
    state.apply(&event, &mut changes);
    changes
}

fn project(state: &mut CockpitState, name: &str) -> Project {
    let project = Project::new(name, format!("/work/{name}")).with_surfaces([Surface::Web]);
    apply(state, BusEvent::Project(Arc::new(project.clone())));
    project
}

fn session(
    state: &mut CockpitState,
    project: &Project,
    title: &str,
    status: AgentStatus,
) -> TaskSession {
    let session = TaskSession::new(title, "prompt", project.root.clone())
        .with_project(project.id)
        .with_agent_status(status);
    apply(state, BusEvent::Session(Arc::new(session.clone())));
    session
}

fn said(session: SessionId, text: &str) -> TraceEvent {
    TraceEvent::new(
        session,
        Stage::Implementer,
        "claude",
        TraceKind::Message,
        text,
    )
}

fn command(session: SessionId, text: &str) -> TraceEvent {
    TraceEvent::new(
        session,
        Stage::Implementer,
        "claude",
        TraceKind::Command,
        text,
    )
    .with_payload(TracePayload::Command {
        command: text.to_owned(),
        exit_code: Some(0),
        output: String::new(),
    })
    .finished()
}

fn titles(sessions: &[&Arc<TaskSession>]) -> Vec<String> {
    sessions
        .iter()
        .map(|session| session.title.clone())
        .collect()
}

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000 + seconds, 0).unwrap()
}

#[test]
fn the_inbox_separates_what_waits_for_the_user_from_what_is_running() {
    let mut state = CockpitState::default();
    let harbor = project(&mut state, "harbor_app");
    let atlas = project(&mut state, "atlas-web");
    session(&mut state, &atlas, "Sticky header", AgentStatus::NeedsYou);
    session(
        &mut state,
        &harbor,
        "Biometric unlock",
        AgentStatus::Working,
    );
    session(
        &mut state,
        &harbor,
        "Currency picker",
        AgentStatus::ReadyForReview,
    );
    session(&mut state, &atlas, "Empty state", AgentStatus::GateFailed);
    session(&mut state, &harbor, "Old task", AgentStatus::Done);

    assert_eq!(
        titles(&state.pending()),
        ["Currency picker", "Sticky header", "Empty state"]
    );
    assert_eq!(titles(&state.in_progress()), ["Biometric unlock"]);
    assert_eq!(
        state.needs_you_count(),
        2,
        "a question and failed checks both need the person, as on Home"
    );
    assert_eq!(state.by_project().len(), 4);
}

#[test]
fn quiet_projects_report_how_their_last_session_ended() {
    let mut state = CockpitState::default();
    let harbor = project(&mut state, "harbor_app");
    let pulse = project(&mut state, "pulse-ios");
    let fresh = project(&mut state, "notes-cli");
    session(
        &mut state,
        &harbor,
        "Biometric unlock",
        AgentStatus::Working,
    );
    let earlier = TaskSession::new("Complication layout", "prompt", "/work/pulse-ios")
        .with_project(pulse.id)
        .with_agent_status(AgentStatus::Failed)
        .with_timestamps(at(0), at(60));
    let later = TaskSession::new("Widget timeline refresh", "prompt", "/work/pulse-ios")
        .with_project(pulse.id)
        .with_agent_status(AgentStatus::Done)
        .with_timestamps(at(100), at(900));
    apply(&mut state, BusEvent::Session(Arc::new(later)));
    apply(&mut state, BusEvent::Session(Arc::new(earlier)));

    let quiet = state.quiet_projects();
    assert_eq!(quiet.len(), 2);
    assert_eq!(quiet[0].0.name, "pulse-ios");
    assert_eq!(quiet[0].1.unwrap().title, "Widget timeline refresh");
    assert_eq!(quiet[1].0.id, fresh.id);
    assert!(quiet[1].1.is_none());
}

#[test]
fn sidebar_groups_place_each_session_once() {
    let mut state = CockpitState::default();
    let harbor = project(&mut state, "harbor_app");
    let atlas = project(&mut state, "atlas-web");
    let unlock = session(
        &mut state,
        &harbor,
        "Biometric unlock",
        AgentStatus::Working,
    );
    session(&mut state, &harbor, "Currency picker", AgentStatus::Working);
    session(&mut state, &atlas, "Sticky header", AgentStatus::NeedsYou);
    let review = session(
        &mut state,
        &atlas,
        "Empty state",
        AgentStatus::ReadyForReview,
    );

    let groups = sidebar_groups(&state, &[], "");
    let layout: Vec<(GroupKey, Vec<String>)> = groups
        .iter()
        .map(|group| (group.key, titles(&group.sessions)))
        .collect();
    assert_eq!(
        layout,
        [
            (
                GroupKey::Active,
                vec![
                    "Biometric unlock".to_owned(),
                    "Currency picker".to_owned(),
                    "Sticky header".to_owned()
                ]
            ),
            (GroupKey::Project(harbor.id), vec![]),
            (GroupKey::Project(atlas.id), vec!["Empty state".to_owned()]),
        ]
    );
    assert_eq!(groups[1].title, "harbor_app");

    let groups = sidebar_groups(&state, &[review.id, unlock.id], "");
    let layout: Vec<(GroupKey, Vec<String>)> = groups
        .iter()
        .map(|group| (group.key, titles(&group.sessions)))
        .collect();
    assert_eq!(
        layout,
        [
            (
                GroupKey::Pinned,
                vec!["Empty state".to_owned(), "Biometric unlock".to_owned()]
            ),
            (
                GroupKey::Active,
                vec!["Currency picker".to_owned(), "Sticky header".to_owned()]
            ),
            (GroupKey::Project(harbor.id), vec![]),
            (GroupKey::Project(atlas.id), vec![]),
        ]
    );
}

#[test]
fn searching_the_sidebar_keeps_only_matching_sessions_and_their_groups() {
    let mut state = CockpitState::default();
    let harbor = project(&mut state, "harbor_app");
    let atlas = project(&mut state, "atlas-web");
    session(
        &mut state,
        &harbor,
        "Biometric unlock",
        AgentStatus::Working,
    );
    session(&mut state, &atlas, "Sticky header", AgentStatus::NeedsYou);
    session(
        &mut state,
        &atlas,
        "Empty state",
        AgentStatus::ReadyForReview,
    );

    let groups = sidebar_groups(&state, &[], "  HEADER ");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].key, GroupKey::Active);
    assert_eq!(titles(&groups[0].sessions), ["Sticky header"]);
    let groups = sidebar_groups(&state, &[], "empty");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].key, GroupKey::Project(atlas.id));
    assert!(sidebar_groups(&state, &[], "nothing like this").is_empty());
}

#[test]
fn trace_events_build_the_session_timeline() {
    let mut state = CockpitState::default();
    let harbor = project(&mut state, "harbor_app");
    let unlock = session(
        &mut state,
        &harbor,
        "Biometric unlock",
        AgentStatus::Working,
    );

    let prompt = TraceEvent::new(unlock.id, Stage::Direct, "You", TraceKind::Prompt, "Do it");
    assert_eq!(
        apply(&mut state, BusEvent::Trace(Arc::new(prompt))),
        [Change::Timeline {
            session: unlock.id,
            change: TimelineChange::Added { at: 0 },
            trimmed_before: 0,
        }]
    );
    let thought = TraceEvent::new(unlock.id, Stage::Direct, "claude", TraceKind::Thought, "hm");
    assert!(apply(&mut state, BusEvent::Trace(Arc::new(thought))).is_empty());
    apply(
        &mut state,
        BusEvent::Trace(Arc::new(command(unlock.id, "flutter analyze"))),
    );

    assert_eq!(state.timeline(unlock.id).unwrap().len(), 2);
    assert!(state.timeline(SessionId::new()).is_none());
}

#[test]
fn traces_for_a_session_nobody_announced_are_ignored() {
    let mut state = CockpitState::default();
    let stranger = SessionId::new();

    let changes = apply(
        &mut state,
        BusEvent::Trace(Arc::new(command(stranger, "cargo test"))),
    );

    assert!(changes.is_empty());
    assert!(state.timeline(stranger).is_none());
}

#[test]
fn protected_sessions_are_never_the_ones_dropped() {
    let mut state = CockpitState::default();
    let harbor = project(&mut state, "harbor_app");
    let kept = session(&mut state, &harbor, "Being read", AgentStatus::Done);
    state.protect([kept.id]);

    let mut removed = Vec::new();
    for index in 0..12 {
        let done = TaskSession::new(format!("Task {index}"), "prompt", harbor.root.clone())
            .with_project(harbor.id)
            .with_agent_status(AgentStatus::Done);
        let changes = apply(&mut state, BusEvent::Session(Arc::new(done)));
        removed.extend(changes.into_iter().filter_map(|change| match change {
            Change::SessionRemoved(id) => Some(id),
            _ => None,
        }));
    }

    assert_eq!(removed.len(), 5);
    assert!(!removed.contains(&kept.id));
    assert!(state.session(kept.id).is_some());
    assert_eq!(state.sessions().len(), 8);
}

#[test]
fn old_ended_sessions_are_dropped_but_each_project_keeps_its_latest() {
    let mut state = CockpitState::default();
    let pulse = project(&mut state, "pulse-ios");
    let harbor = project(&mut state, "harbor_app");
    let kept = TaskSession::new("Widget timeline refresh", "prompt", "/work/pulse-ios")
        .with_project(pulse.id)
        .with_agent_status(AgentStatus::Done)
        .with_timestamps(at(0), at(10));
    apply(&mut state, BusEvent::Session(Arc::new(kept.clone())));

    let mut removed = Vec::new();
    let mut ended = Vec::new();
    for index in 0..10 {
        let mut finished = session(
            &mut state,
            &harbor,
            &format!("Task {index}"),
            AgentStatus::Working,
        );
        apply(
            &mut state,
            BusEvent::Trace(Arc::new(command(finished.id, "cargo test"))),
        );
        finished.agent_status = AgentStatus::Done;
        finished.updated_at = at(100 + index);
        let changes = apply(&mut state, BusEvent::Session(Arc::new(finished.clone())));
        removed.extend(changes.into_iter().filter_map(|change| match change {
            Change::SessionRemoved(id) => Some(id),
            _ => None,
        }));
        ended.push(finished.id);
    }

    assert_eq!(removed, [ended[0], ended[1], ended[2]]);
    assert!(state.session(kept.id).is_some());
    assert!(state.session(ended[0]).is_none());
    assert!(state.timeline(ended[0]).is_none());
    assert!(state.timeline(ended[9]).is_some());
    assert_eq!(state.last_ended(harbor.id).unwrap().id, ended[9]);
}

#[test]
fn a_very_long_timeline_is_trimmed_from_the_top() {
    let mut state = CockpitState::default();
    let harbor = project(&mut state, "harbor_app");
    let long = session(&mut state, &harbor, "Long task", AgentStatus::Working);
    let mut resets = 0;
    for index in 0..1_501 {
        let changes = apply(
            &mut state,
            BusEvent::Trace(Arc::new(said(long.id, &format!("step {index}")))),
        );
        resets += changes
            .iter()
            .filter(|change| matches!(change, Change::TimelineTrimmed(_)))
            .count();
    }

    assert_eq!(resets, 1);
    assert_eq!(state.timeline(long.id).unwrap().len(), 1_125);
}
