use std::sync::{Arc, Barrier};
use std::thread;

use ade_core::{
    AgentKind, AgentStatus, BusEvent, DiffStat, GateResult, GateStatus, Guest, HandoffPacket,
    SessionId, Stage, Store, StoreError, TaskSession, ToolStatus, TraceEvent, TraceKind,
    TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};

fn at(millis: i64) -> DateTime<Utc> {
    DateTime::from_timestamp_millis(1_800_000_000_000 + millis).unwrap()
}

fn event(session_id: SessionId, summary: &str, started_millis: i64) -> TraceEvent {
    TraceEvent::new(
        session_id,
        Stage::Implementer,
        "Implementer-1",
        TraceKind::ToolCall,
        summary,
    )
    .with_timestamps(at(started_millis), None)
}

#[test]
fn migrations_apply_once_and_survive_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("usta.sqlite");

    let session = TaskSession::new("Persisted", "prompt", "/tmp/project");
    {
        let store = Store::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), 20);
        store.upsert_session(&session).unwrap();
    }

    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.schema_version().unwrap(), 20);
    assert_eq!(reopened.session(session.id).unwrap(), Some(session));
}

#[test]
fn a_new_history_that_several_open_at_once_opens_for_each() {
    for _ in 0..20 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("ade.sqlite");
        let together = Barrier::new(4);
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    together.wait();
                    let store = Store::open(&path).unwrap();
                    assert_eq!(store.schema_version().unwrap(), 20);
                });
            }
        });
    }
}

#[test]
fn newer_schema_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("future.sqlite");
    {
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection.pragma_update(None, "user_version", 99).unwrap();
    }

    let error = Store::open(&path).unwrap_err();
    assert!(matches!(
        error,
        StoreError::SchemaTooNew {
            found: 99,
            supported: 20
        }
    ));
}

#[test]
fn session_upsert_inserts_then_updates() {
    let store = Store::open_in_memory().unwrap();
    let mut session = TaskSession::new("Add login", "Implement login", "/tmp/project")
        .with_branch("feature/login")
        .with_slot(1);
    store.upsert_session(&session).unwrap();
    assert_eq!(store.session(session.id).unwrap(), Some(session.clone()));

    session.stage = Stage::Gate;
    session.agent_status = AgentStatus::GateFailed;
    session.gate_status = GateStatus::Failed;
    session.diff = DiffStat {
        added: 184,
        removed: 42,
        files: 7,
    };
    session.updated_at = session.created_at + TimeDelta::seconds(5);
    store.upsert_session(&session).unwrap();

    assert_eq!(store.sessions().unwrap(), vec![session.clone()]);
    assert_eq!(store.session(SessionId::new()).unwrap(), None);
}

#[test]
fn sessions_are_listed_most_recently_updated_first() {
    let store = Store::open_in_memory().unwrap();
    let older = TaskSession::new("Older", "p", "/tmp/a").with_timestamps(at(0), at(10));
    let newer = TaskSession::new("Newer", "p", "/tmp/b").with_timestamps(at(5), at(20));
    store.upsert_session(&older).unwrap();
    store.upsert_session(&newer).unwrap();

    let titles: Vec<String> = store
        .sessions()
        .unwrap()
        .into_iter()
        .map(|session| session.title)
        .collect();
    assert_eq!(titles, ["Newer", "Older"]);
}

#[test]
fn trace_events_are_ordered_and_scoped_to_their_session() {
    let store = Store::open_in_memory().unwrap();
    let session_id = SessionId::new();
    let other_session = SessionId::new();
    let second = event(session_id, "second", 20);
    let first = event(session_id, "first", 10);
    let foreign = event(other_session, "foreign", 15);
    for item in [&second, &first, &foreign] {
        store.upsert_trace_event(item).unwrap();
    }

    let stored = store.trace_events(session_id).unwrap();
    assert_eq!(stored, vec![first, second]);
    assert_eq!(store.trace_event_count(session_id).unwrap(), 2);
    assert_eq!(store.trace_event_count(other_session).unwrap(), 1);
}

#[test]
fn trace_event_upsert_replaces_the_running_row_with_its_result() {
    let store = Store::open_in_memory().unwrap();
    let session_id = SessionId::new();
    let running = event(session_id, "Read main.rs", 10).with_payload(TracePayload::Tool {
        tool: "Read".into(),
        input: serde_json::json!({ "file_path": "src/main.rs" }),
        output: None,
        status: ToolStatus::Running,
    });
    store.upsert_trace_event(&running).unwrap();

    let completed = running
        .clone()
        .with_payload(TracePayload::Tool {
            tool: "Read".into(),
            input: serde_json::json!({ "file_path": "src/main.rs" }),
            output: Some("fn main() {}".into()),
            status: ToolStatus::Completed,
        })
        .with_timestamps(at(10), Some(at(250)));
    store.upsert_trace_event(&completed).unwrap();

    let stored = store.trace_events(session_id).unwrap();
    assert_eq!(stored, vec![completed]);
    assert_eq!(stored[0].duration(), Some(TimeDelta::milliseconds(240)));
}

#[test]
fn latest_handoff_is_selected_per_target_stage() {
    let store = Store::open_in_memory().unwrap();
    let session_id = SessionId::new();
    let mut plan = HandoffPacket::new(session_id, Stage::Planner, Stage::Implementer, "Build it");
    plan.created_at = at(0);
    let mut retry = HandoffPacket::new(session_id, Stage::Gate, Stage::Implementer, "Build it")
        .with_gate_results(vec![
            GateResult::new("tests", "cargo test", GateStatus::Failed).with_output("boom"),
        ])
        .with_attempt(2);
    retry.created_at = at(100);
    let mut review = HandoffPacket::new(session_id, Stage::Gate, Stage::Reviewer, "Build it");
    review.created_at = at(200);
    for packet in [&plan, &retry, &review] {
        store.insert_handoff(packet).unwrap();
    }

    assert_eq!(
        store.handoffs(session_id).unwrap(),
        vec![plan, retry.clone(), review.clone()]
    );
    assert_eq!(
        store
            .latest_handoff(session_id, Stage::Implementer)
            .unwrap(),
        Some(retry)
    );
    assert_eq!(
        store.latest_handoff(session_id, Stage::Reviewer).unwrap(),
        Some(review)
    );
    assert_eq!(store.latest_handoff(session_id, Stage::Qa).unwrap(), None);
}

#[test]
fn record_persists_a_mixed_batch() {
    let store = Store::open_in_memory().unwrap();
    let session = TaskSession::new("Batch", "prompt", "/tmp/project");
    let trace = event(session.id, "Edit lib.rs", 1);
    let packet = HandoffPacket::new(session.id, Stage::Planner, Stage::Implementer, "Do it");

    store
        .record(&[
            BusEvent::Session(Arc::new(session.clone())),
            BusEvent::Trace(Arc::new(trace.clone())),
            BusEvent::Handoff(Arc::new(packet.clone())),
        ])
        .unwrap();

    assert_eq!(store.session(session.id).unwrap(), Some(session.clone()));
    assert_eq!(store.trace_events(session.id).unwrap(), vec![trace]);
    assert_eq!(store.handoffs(session.id).unwrap(), vec![packet]);
}

#[test]
fn whose_session_it_is_comes_back_from_the_store() {
    let folder = tempfile::tempdir().unwrap();
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    let own = Guest::named("own-open", "Open").run_by("open acp");
    let guest = Guest::named("gemini", "Gemini CLI").always_asking(true);
    for guest in [own, guest] {
        let session = TaskSession::new("Cart", "", "/work/shop").with_guest(guest);
        store.upsert_session(&session).unwrap();
        let kept = store.session(session.id).unwrap().unwrap();
        assert_eq!(kept, session);
        assert_eq!(kept.agent, AgentKind::Acp);
    }
}
