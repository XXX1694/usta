#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{EventBus, SessionId, Stage, Store, TraceEvent, TraceKind, spawn_recorder};

fn trace(session: SessionId, summary: &str) -> TraceEvent {
    TraceEvent::new(
        session,
        Stage::Planner,
        "Planner",
        TraceKind::Message,
        summary,
    )
}

fn refuse(path: &Path, condition: &str) -> rusqlite::Connection {
    let other = rusqlite::Connection::open(path).unwrap();
    other
        .execute_batch(&format!(
            "CREATE TRIGGER refuse BEFORE INSERT ON trace_events WHEN {condition}
             BEGIN SELECT RAISE(ABORT, 'refused'); END;"
        ))
        .unwrap();
    other
}

fn summaries(store: &Store, session: SessionId) -> Vec<String> {
    let events = store.trace_events(session).unwrap();
    events.iter().map(|event| event.summary.clone()).collect()
}

fn opened(folder: &Path) -> (std::path::PathBuf, Arc<Store>) {
    let path = folder.join("usta.db");
    let store = Arc::new(Store::open(&path).unwrap());
    (path, store)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_database_held_by_another_program_loses_no_event_and_no_order() {
    let folder = tempfile::tempdir().unwrap();
    let (path, store) = opened(folder.path());
    let bus = EventBus::new(4096);
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let session = SessionId::new();
    let other = rusqlite::Connection::open(&path).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    for number in 0..20 {
        bus.publish_trace(trace(session, &format!("held {number}")));
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    other.execute_batch("COMMIT;").unwrap();
    bus.publish_trace(trace(session, "after"));
    let mut wrote = false;
    for _ in 0..20 {
        wrote = tokio::time::timeout(Duration::from_secs(35), recorder.flush())
            .await
            .expect("a flush never waits longer than thirty seconds");
        if wrote {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert!(wrote);
    let mut wanted: Vec<String> = (0..20).map(|number| format!("held {number}")).collect();
    wanted.push("after".to_owned());
    assert_eq!(summaries(&store, session), wanted);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_event_the_store_refuses_is_given_up_alone() {
    let folder = tempfile::tempdir().unwrap();
    let (path, store) = opened(folder.path());
    let _other = refuse(&path, "NEW.summary = 'poison'");
    let bus = EventBus::new(1024);
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let session = SessionId::new();
    for summary in ["before", "poison", "after"] {
        bus.publish_trace(trace(session, summary));
    }
    drop(bus);
    tokio::time::timeout(Duration::from_secs(40), recorder.finished())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(summaries(&store, session), ["before", "after"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn it_tries_again_by_itself_when_nothing_new_arrives() {
    let folder = tempfile::tempdir().unwrap();
    let (path, store) = opened(folder.path());
    let bus = EventBus::new(1024);
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let session = SessionId::new();
    let other = rusqlite::Connection::open(&path).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    bus.publish_trace(trace(session, "alone"));
    tokio::time::sleep(Duration::from_secs(12)).await;
    other.execute_batch("COMMIT;").unwrap();
    tokio::time::sleep(Duration::from_secs(8)).await;
    assert_eq!(summaries(&store, session), ["alone"]);
    drop(recorder);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn at_the_end_it_goes_on_trying_for_five_seconds() {
    let folder = tempfile::tempdir().unwrap();
    let (path, store) = opened(folder.path());
    let bus = EventBus::new(1024);
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let session = SessionId::new();
    bus.publish_trace(trace(session, "first"));
    assert!(recorder.flush().await);
    let other = refuse_busy(&path);
    bus.publish_trace(trace(session, "last"));
    drop(bus);
    tokio::time::sleep(Duration::from_secs(4)).await;
    other.execute_batch("COMMIT;").unwrap();
    tokio::time::timeout(Duration::from_secs(40), recorder.finished())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(summaries(&store, session), ["first", "last"]);
}

fn refuse_busy(path: &Path) -> rusqlite::Connection {
    let other = rusqlite::Connection::open(path).unwrap();
    other.busy_timeout(Duration::from_secs(5)).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    other
}
