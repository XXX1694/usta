#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::{
    ActivityItem, ActivityState, AgentKind, AgentStatus, BusEvent, Cause, ContextUsage,
    DetailLevel, Limit, PlanUsage, Project, SessionId, SessionTask, Stage, Store, Surface,
    TaskSession, TaskState, TraceEvent, TraceKind, Trouble,
};
use chrono::{DateTime, Utc};

const SCHEMA_V1: &str = "CREATE TABLE sessions (
        id TEXT PRIMARY KEY NOT NULL, title TEXT NOT NULL, prompt TEXT NOT NULL,
        project_root TEXT NOT NULL, branch TEXT, slot INTEGER, stage TEXT NOT NULL,
        agent_status TEXT NOT NULL, gate_status TEXT NOT NULL, permission_mode TEXT NOT NULL,
        diff_added INTEGER NOT NULL, diff_removed INTEGER NOT NULL, diff_files INTEGER NOT NULL,
        created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
    );
    CREATE TABLE trace_events (
        id TEXT PRIMARY KEY NOT NULL, session_id TEXT NOT NULL, parent_id TEXT,
        stage TEXT NOT NULL, agent TEXT NOT NULL, kind TEXT NOT NULL, summary TEXT NOT NULL,
        payload TEXT NOT NULL, started_at INTEGER NOT NULL, finished_at INTEGER
    );
    CREATE INDEX trace_events_by_session ON trace_events (session_id, started_at, id);
    CREATE TABLE handoff_packets (
        id TEXT PRIMARY KEY NOT NULL, session_id TEXT NOT NULL, from_stage TEXT NOT NULL,
        to_stage TEXT NOT NULL, attempt INTEGER NOT NULL, body TEXT NOT NULL,
        created_at INTEGER NOT NULL
    );
    CREATE INDEX handoff_packets_by_session ON handoff_packets (session_id, created_at, id);";

fn at(millis: i64) -> DateTime<Utc> {
    DateTime::from_timestamp_millis(1_800_000_000_000 + millis).unwrap()
}

#[test]
fn a_version_1_database_is_upgraded_in_place_and_keeps_its_rows() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("old.sqlite");
    let session_id = SessionId::new();
    let prompt = TraceEvent::new(session_id, Stage::Direct, "You", TraceKind::Prompt, "Do it");
    let tool = TraceEvent::new(
        session_id,
        Stage::Planner,
        "Planner",
        TraceKind::ToolCall,
        "Read",
    );
    let gate = TraceEvent::new(
        session_id,
        Stage::Gate,
        "Gate",
        TraceKind::GateCheck,
        "check",
    );
    {
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection.execute_batch(SCHEMA_V1).unwrap();
        connection.pragma_update(None, "user_version", 1).unwrap();
        connection
            .execute(
                "INSERT INTO sessions VALUES (?1, 'Legacy', 'prompt', '/work/legacy', NULL, NULL, \
                 'implementer', 'needs_approval', 'not_run', 'default', 3, 1, 2, ?2, ?2)",
                rusqlite::params![session_id.to_string(), at(0).timestamp_millis()],
            )
            .unwrap();
        for (ix, (event, kind)) in [
            (&prompt, "prompt"),
            (&tool, "tool_call"),
            (&gate, "gate_check"),
        ]
        .into_iter()
        .enumerate()
        {
            connection
                .execute(
                    "INSERT INTO trace_events VALUES (?1, ?2, NULL, 'direct', 'agent', ?3, \
                     'summary', '{\"type\":\"none\"}', ?4, NULL)",
                    rusqlite::params![
                        event.id.to_string(),
                        session_id.to_string(),
                        kind,
                        at(ix as i64).timestamp_millis()
                    ],
                )
                .unwrap();
        }
    }

    let store = Store::open(&path).unwrap();

    assert_eq!(store.schema_version().unwrap(), 9);
    let session = store.session(session_id).unwrap().unwrap();
    assert_eq!(session.title, "Legacy");
    assert_eq!(session.agent_status, AgentStatus::NeedsYou);
    assert_eq!(session.agent, AgentKind::Claude);
    assert_eq!(session.project_id, None);
    assert!(session.tasks.is_empty());
    assert_eq!(session.context, None);
    assert_eq!(session.diff.files, 2);

    let levels: Vec<DetailLevel> = store
        .trace_events(session_id)
        .unwrap()
        .iter()
        .map(|event| event.level)
        .collect();
    assert_eq!(
        levels,
        [DetailLevel::Task, DetailLevel::Raw, DetailLevel::Activity]
    );
    assert!(store.projects().unwrap().is_empty());
    assert!(store.activities(session_id).unwrap().is_empty());
}

#[test]
fn projects_round_trip_in_registration_order_and_update_in_place() {
    let store = Store::open_in_memory().unwrap();
    let harbor = Project::new("harbor_app", "/work/harbor_app")
        .with_stack("Flutter")
        .with_surfaces([Surface::IosSim, Surface::Android])
        .with_timestamps(at(0), at(0));
    let ledger = Project::new("ledger-api", "/work/ledger-api")
        .with_surfaces([Surface::Runtime])
        .with_max_slots(1)
        .with_timestamps(at(5), at(5));
    store.upsert_project(&ledger).unwrap();
    store.upsert_project(&harbor).unwrap();

    assert_eq!(
        store.projects().unwrap(),
        vec![harbor.clone(), ledger.clone()]
    );
    assert_eq!(store.project(ledger.id).unwrap(), Some(ledger));

    let widened = harbor
        .clone()
        .with_surfaces([Surface::IosSim, Surface::Android, Surface::Web])
        .with_timestamps(at(0), at(9));
    store.upsert_project(&widened).unwrap();
    assert_eq!(store.project(harbor.id).unwrap(), Some(widened));
    assert_eq!(store.projects().unwrap().len(), 2);
}

#[test]
fn sessions_keep_their_cockpit_fields_and_are_listed_per_project() {
    let store = Store::open_in_memory().unwrap();
    let harbor = Project::new("harbor_app", "/work/harbor_app");
    let atlas = Project::new("atlas-web", "/work/atlas-web");

    let mut rich = TaskSession::new("Biometric unlock", "prompt", "/work/harbor_app")
        .with_project(harbor.id)
        .with_agent(AgentKind::Codex)
        .with_model("codex")
        .with_slot(2)
        .with_agent_status(AgentStatus::NeedsYou)
        .with_tasks(vec![SessionTask::new("Port"), SessionTask::new("Bloc")])
        .with_timestamps(at(0), at(10));
    rich.tasks[0].state = TaskState::Done;
    rich.activity = Some("Implementer · working on AuthBloc".into());
    rich.attention = Some("Allow Bash: flutter pub add local_auth".into());
    rich.context = Some(ContextUsage {
        used_tokens: 61_400,
        window_tokens: 200_000,
    });
    rich.plan = Some(PlanUsage {
        five_hour_percent: Some(41),
        weekly_percent: Some(18),
        five_hour_resets_at: Some(at(7_200)),
        weekly_resets_at: Some(at(360_000)),
    });
    rich.trouble = Some(
        Trouble::new(Cause::Limit(Limit::FiveHour))
            .with_code("rate_limit")
            .with_words("You've hit your session limit · resets 3:45pm")
            .resetting(Some(at(7_200))),
    );
    rich.agent_session = Some("0b7c1f0e-5d0c-4c57-9a43-0f1f6f3c2a11".into());
    rich.transcript = Some("/home/dev/.claude/projects/-work-harbor/0b7c1f0e.jsonl".into());
    let plain = TaskSession::new("Empty state", "prompt", "/work/atlas-web")
        .with_project(atlas.id)
        .with_timestamps(at(0), at(20));
    let loose = TaskSession::new("Scratch shell", "", "/tmp").with_timestamps(at(0), at(30));
    for session in [&rich, &plain, &loose] {
        store.upsert_session(session).unwrap();
    }

    assert_eq!(store.session(rich.id).unwrap(), Some(rich.clone()));
    assert_eq!(store.session(loose.id).unwrap(), Some(loose.clone()));
    assert_eq!(store.project_sessions(harbor.id).unwrap(), vec![rich]);
    assert_eq!(
        store.project_sessions(atlas.id).unwrap(),
        vec![plain.clone()]
    );
    assert_eq!(store.sessions().unwrap()[0], loose);
    assert_eq!(store.sessions().unwrap().len(), 3);
}

#[test]
fn activity_rows_update_in_place_and_own_their_raw_events() {
    let store = Store::open_in_memory().unwrap();
    let session_id = SessionId::new();
    let working = ActivityItem::new(session_id, "Implementer", "working on AuthBloc")
        .with_timestamps(at(0), None);
    let gate = ActivityItem::new(session_id, "Gate", "flutter test").with_timestamps(at(50), None);
    store.upsert_activity(&gate).unwrap();
    store.upsert_activity(&working).unwrap();

    let edit = TraceEvent::new(
        session_id,
        Stage::Implementer,
        "Implementer",
        TraceKind::FileEdit,
        "Edit auth_bloc.dart (+12 −4)",
    )
    .with_activity(working.id)
    .with_timestamps(at(10), Some(at(11)));
    let check = TraceEvent::new(
        session_id,
        Stage::Gate,
        "Gate",
        TraceKind::GateCheck,
        "flutter test",
    )
    .with_activity(gate.id)
    .with_level(DetailLevel::Raw)
    .with_timestamps(at(60), None);
    store.upsert_trace_event(&check).unwrap();
    store.upsert_trace_event(&edit).unwrap();

    let mut finished = working.clone().with_text("finished AuthBloc (2 files)");
    finished.set_state(ActivityState::Done);
    let finished = finished.with_timestamps(at(0), Some(at(40)));
    store.upsert_activity(&finished).unwrap();

    assert_eq!(
        store.activities(session_id).unwrap(),
        vec![finished.clone(), gate.clone()]
    );
    assert_eq!(
        store.activity_trace_events(working.id).unwrap(),
        vec![edit.clone()]
    );
    assert_eq!(
        store.activity_trace_events(gate.id).unwrap(),
        vec![check.clone()]
    );
    assert_eq!(store.trace_events(session_id).unwrap(), vec![edit, check]);
    assert!(store.activities(SessionId::new()).unwrap().is_empty());
}

#[test]
fn record_persists_projects_and_activity_rows_from_the_bus() {
    let store = Store::open_in_memory().unwrap();
    let project = Project::new("atlas-web", "/work/atlas-web").with_surfaces([Surface::Web]);
    let session =
        TaskSession::new("Sticky header", "prompt", "/work/atlas-web").with_project(project.id);
    let item = ActivityItem::new(session.id, "Planner", "split the task into 3 parts")
        .with_state(ActivityState::Done);

    store
        .record(&[
            BusEvent::Project(Arc::new(project.clone())),
            BusEvent::Session(Arc::new(session.clone())),
            BusEvent::Activity(Arc::new(item.clone())),
        ])
        .unwrap();

    assert_eq!(store.projects().unwrap(), vec![project]);
    assert_eq!(
        store.project_sessions(session.project_id.unwrap()).unwrap(),
        vec![session.clone()]
    );
    assert_eq!(store.activities(session.id).unwrap(), vec![item]);
}
