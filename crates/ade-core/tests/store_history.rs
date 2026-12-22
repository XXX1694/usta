#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::{
    ActivityItem, AgentStatus, BusEvent, HandoffPacket, Project, ProjectId, SessionId, Stage,
    Store, TaskSession, TraceEvent, TraceKind,
};
use chrono::{DateTime, TimeDelta, Utc};

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000, 0).unwrap() + TimeDelta::seconds(seconds)
}

fn kept(store: &Store, project: ProjectId, title: &str, seconds: i64) -> TaskSession {
    let session = TaskSession::new(title, "prompt", "/work/harbor")
        .with_project(project)
        .with_agent_status(AgentStatus::Done)
        .with_timestamps(at(seconds), at(seconds));
    store.upsert_session(&session).unwrap();
    session
}

fn project(store: &Store) -> ProjectId {
    let project = Project::new("harbor", "/work/harbor");
    store.upsert_project(&project).unwrap();
    project.id
}

fn said(id: SessionId) -> TraceEvent {
    TraceEvent::new(id, Stage::Direct, "claude", TraceKind::Message, "Done")
}

fn told(id: SessionId) -> Vec<BusEvent> {
    vec![
        BusEvent::Trace(Arc::new(said(id))),
        BusEvent::Activity(Arc::new(ActivityItem::new(id, "agent", "Reading"))),
        BusEvent::Handoff(Arc::new(HandoffPacket::new(
            id,
            Stage::Planner,
            Stage::Implementer,
            "task",
        ))),
    ]
}

fn counted(store: &Store, id: SessionId) -> (usize, usize, usize) {
    (
        store.trace_events(id).unwrap().len(),
        store.activities(id).unwrap().len(),
        store.handoffs(id).unwrap().len(),
    )
}

fn titles(sessions: &[TaskSession]) -> Vec<&str> {
    sessions
        .iter()
        .map(|session| session.title.as_str())
        .collect()
}

#[test]
fn deleting_a_session_takes_its_history_and_nothing_else() {
    let store = Store::open_in_memory().unwrap();
    let project = project(&store);
    let gone = kept(&store, project, "Gone", 1);
    let stays = kept(&store, project, "Stays", 2);
    store.record(&told(gone.id)).unwrap();
    store.record(&told(stays.id)).unwrap();

    store.delete_session(gone.id).unwrap();

    assert_eq!(store.session(gone.id).unwrap(), None);
    assert_eq!(counted(&store, gone.id), (0, 0, 0));
    assert!(store.session(stays.id).unwrap().is_some());
    assert_eq!(counted(&store, stays.id), (1, 1, 1));
}

#[test]
fn what_arrives_late_for_a_deleted_session_is_not_kept() {
    let store = Store::open_in_memory().unwrap();
    let project = project(&store);
    let gone = kept(&store, project, "Gone", 1);
    store.record(&[BusEvent::SessionDeleted(gone.id)]).unwrap();

    let mut late = told(gone.id);
    late.push(BusEvent::Session(Arc::new(gone.clone())));
    store.record(&late).unwrap();
    store.upsert_session(&gone).unwrap();

    assert_eq!(store.session(gone.id).unwrap(), None);
    assert_eq!(counted(&store, gone.id), (0, 0, 0));
}

#[test]
fn the_name_the_person_gave_outlives_the_automatic_ones() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("usta.db");
    let store = Store::open(&path).unwrap();
    let project = project(&store);
    let mut session = kept(&store, project, "Fix the login", 1);
    session.rename("Login, second try");
    store.keep_marks(&session).unwrap();

    let mut automatic = session.clone();
    automatic.title = "Name from the status line".to_owned();
    automatic.given_title = None;
    store.upsert_session(&automatic).unwrap();
    drop(store);

    let reopened = Store::open(&path).unwrap();
    let read = reopened.session(session.id).unwrap().unwrap();
    assert_eq!(read.title, "Login, second try");
    assert_eq!(read.given_title.as_deref(), Some("Login, second try"));
}

#[test]
fn marks_on_a_session_the_recorder_has_not_written_yet_are_not_lost() {
    let store = Store::open_in_memory().unwrap();
    let mut session = TaskSession::new("New session", "", "/work/harbor");
    session.rename("Named at once");

    store.keep_marks(&session).unwrap();

    let read = store.session(session.id).unwrap().unwrap();
    assert_eq!(read.title, "Named at once");
}

#[test]
fn a_session_that_runs_again_leaves_the_archive() {
    let store = Store::open_in_memory().unwrap();
    let project = project(&store);
    let mut session = kept(&store, project, "Put away", 1);
    session.archived = true;
    store.keep_marks(&session).unwrap();
    session.archived = false;
    store.upsert_session(&session).unwrap();
    assert!(store.session(session.id).unwrap().unwrap().archived);

    session.agent_status = AgentStatus::Idle;
    store.upsert_session(&session).unwrap();
    assert!(!store.session(session.id).unwrap().unwrap().archived);
}

#[test]
fn earlier_sessions_are_counted_and_read_in_pages_past_those_in_the_window() {
    let store = Store::open_in_memory().unwrap();
    let project = project(&store);
    let all: Vec<TaskSession> = (0..5)
        .map(|n| kept(&store, project, &format!("Session {n}"), n))
        .collect();
    let mut hidden = kept(&store, project, "Put away", 9);
    hidden.archived = true;
    store.keep_marks(&hidden).unwrap();
    let held = [all[4].id];

    let mut counts: Vec<(bool, usize)> = store
        .earlier_counts(&held)
        .unwrap()
        .into_iter()
        .map(|count| (count.archived, count.count))
        .collect();
    counts.sort_unstable();
    assert_eq!(counts, [(false, 4), (true, 1)]);

    let page = store.earlier_sessions(project, false, &held, 2).unwrap();
    assert_eq!(titles(&page), ["Session 3", "Session 2"]);
    let put_away = store.earlier_sessions(project, true, &held, 10).unwrap();
    assert_eq!(titles(&put_away), ["Put away"]);
    let names: Vec<String> = store
        .earlier_titles(&held, 3)
        .unwrap()
        .into_iter()
        .map(|found| found.title)
        .collect();
    assert_eq!(names, ["Session 3", "Session 2", "Session 1"]);
    let recent = store.recent_sessions(2).unwrap();
    assert_eq!(titles(&recent), ["Session 4", "Session 3"]);
}
