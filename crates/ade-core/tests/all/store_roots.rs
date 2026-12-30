use std::sync::Arc;

use ade_core::{BusEvent, Project, Stage, Store, StoreError, TaskSession, TraceEvent, TraceKind};
use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000 + seconds, 0).unwrap()
}

fn project(name: &str, root: &str, created: i64) -> Project {
    Project::new(name, root).with_timestamps(at(created), at(created))
}

fn names(store: &Store) -> Vec<String> {
    store
        .projects()
        .unwrap()
        .into_iter()
        .map(|project| project.name)
        .collect()
}

#[test]
fn a_second_project_with_the_same_folder_is_refused_with_its_owner() {
    let store = Store::open_in_memory().unwrap();
    let first = project("ledger", "/work/ledger", 0);
    store.upsert_project(&first).unwrap();

    let second = project("ledger copy", "/work/ledger", 5);
    let refused = store.upsert_project(&second).unwrap_err();

    match refused {
        StoreError::RootTaken { root, owner } => {
            assert_eq!(root, "/work/ledger");
            assert_eq!(owner, first.id.to_string());
        }
        other => panic!("expected RootTaken, got {other:?}"),
    }
    assert_eq!(names(&store), ["ledger"]);
}

#[test]
fn one_folder_written_in_several_ways_is_one_project() {
    let store = Store::open_in_memory().unwrap();
    let first = project("app", "/work/app", 0);
    store.upsert_project(&first).unwrap();

    for (at, written) in ["/work/app/", "/work//app", "/work/./app/."]
        .into_iter()
        .enumerate()
    {
        let mut again = project("app again", "/elsewhere", 5 + at as i64);
        again.root = written.into();
        match store.upsert_project(&again).unwrap_err() {
            StoreError::RootTaken { root, owner } => {
                assert_eq!((root.as_str(), owner), ("/work/app", first.id.to_string()));
            }
            other => panic!("{written}: expected RootTaken, got {other:?}"),
        }
    }
    store
        .upsert_project(&project("app two", "/work/app two/", 9))
        .unwrap();

    assert_eq!(names(&store), ["app", "app two"]);
    let kept = store.projects().unwrap();
    let roots: Vec<_> = kept.iter().map(|it| it.root.to_str().unwrap()).collect();
    assert_eq!(roots, ["/work/app", "/work/app two"]);
}

#[test]
fn a_folder_kept_with_a_slash_at_its_end_is_known_without_it() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("usta.db");
    let first = project("app", "/work/app", 0);
    let session = TaskSession::new("Fix rounding", "prompt", "/work/app/").with_project(first.id);
    let store = Store::open(&path).unwrap();
    store.upsert_project(&first).unwrap();
    store.upsert_session(&session).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute("UPDATE projects SET root = '/work/app/'", [])
        .unwrap();

    let again = store.upsert_project(&project("app again", "/work/app", 5));

    assert!(matches!(again, Err(StoreError::RootTaken { .. })));
    let old = store.projects().unwrap()[0].root.clone();
    assert_eq!(old.to_str(), Some("/work/app"));
    let moved = store
        .rehouse_sessions(first.id, &old, "/work/new".as_ref(), &[])
        .unwrap();
    assert_eq!(moved, 1);
}

#[test]
fn an_old_store_with_both_spellings_of_a_folder_still_saves_both() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("usta.db");
    let (first, second) = (
        project("app", "/work/app", 0),
        project("app again", "/work/other", 5),
    );
    let store = Store::open(&path).unwrap();
    store.upsert_project(&first).unwrap();
    store.upsert_project(&second).unwrap();
    let raw = Connection::open(&path).unwrap();
    raw.execute(
        "UPDATE projects SET root = '/work/app/' WHERE id = ?1",
        params![second.id.to_string()],
    )
    .unwrap();

    for (at, known) in store.projects().unwrap().into_iter().enumerate() {
        assert_eq!(known.root.to_str(), Some("/work/app"));
        let position = 7 + u32::try_from(at).unwrap();
        store
            .upsert_project(&known.with_position(position))
            .unwrap();
    }

    let positions: Vec<u32> = store
        .projects()
        .unwrap()
        .iter()
        .map(|it| it.position)
        .collect();
    assert_eq!(positions, [7, 8]);
    let mut other = project("other", "/work/third", 9);
    store.upsert_project(&other).unwrap();
    other.root = "/work/app".into();
    let moved = store.upsert_project(&other);
    assert!(matches!(moved, Err(StoreError::RootTaken { .. })));
}

#[test]
fn a_project_updated_in_place_keeps_its_own_folder() {
    let store = Store::open_in_memory().unwrap();
    let ledger = project("ledger", "/work/ledger", 0);
    store.upsert_project(&ledger).unwrap();

    store
        .upsert_project(&ledger.clone().with_position(3))
        .unwrap();

    assert_eq!(store.projects().unwrap()[0].position, 3);
}

#[test]
fn a_duplicate_in_a_batch_is_skipped_and_the_rest_of_the_batch_is_kept() {
    let store = Store::open_in_memory().unwrap();
    let first = project("ledger", "/work/ledger", 0);
    let second = project("ledger copy", "/work/ledger", 5);
    let session = TaskSession::new("Fix rounding", "prompt", "/work/ledger").with_project(first.id);
    let trace = TraceEvent::new(
        session.id,
        Stage::Implementer,
        "Implementer-1",
        TraceKind::ToolCall,
        "Read src/rates.rs",
    );

    store
        .record(&[
            BusEvent::Project(Arc::new(first.clone())),
            BusEvent::Project(Arc::new(second)),
            BusEvent::Session(Arc::new(session.clone())),
            BusEvent::Trace(Arc::new(trace.clone())),
        ])
        .unwrap();

    assert_eq!(names(&store), ["ledger"]);
    assert!(store.session(session.id).unwrap().is_some());
    assert_eq!(store.trace_event_count(session.id).unwrap(), 1);
}

#[test]
fn an_older_store_with_duplicate_folders_keeps_the_oldest_project_and_its_sessions() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("usta.db");
    let oldest = project("ledger", "/work/ledger", 0);
    let copy = project("ledger copy", "/work/ledger", 5);
    let other = project("atlas", "/work/atlas", 9);
    let on_copy = TaskSession::new("On the copy", "prompt", "/work/ledger").with_project(copy.id);
    {
        let store = Store::open(&path).unwrap();
        store.upsert_project(&oldest).unwrap();
        store.upsert_project(&other).unwrap();
        store.upsert_session(&on_copy).unwrap();
    }
    {
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "DROP TABLE heard_words;
                 DROP TABLE heard_events;
                 DROP INDEX sessions_not_heard;
                 ALTER TABLE sessions DROP COLUMN heard;
                 DROP INDEX projects_by_root;
                 ALTER TABLE sessions DROP COLUMN effort;
                 ALTER TABLE sessions DROP COLUMN orchestrates;
                 ALTER TABLE sessions DROP COLUMN given_title;
                 ALTER TABLE sessions DROP COLUMN archived;
                 ALTER TABLE sessions DROP COLUMN trouble;
                 ALTER TABLE sessions DROP COLUMN plan_five_hour_resets;
                 ALTER TABLE sessions DROP COLUMN plan_weekly_resets;
                 DROP INDEX trace_events_by_parent;
                 DROP INDEX trace_events_landmarks;
                 ALTER TABLE sessions DROP COLUMN packed_at;
                 ALTER TABLE sessions DROP COLUMN freed;
                 DROP INDEX trace_events_outputs;
                 DROP INDEX trace_events_git;
                 ALTER TABLE trace_events DROP COLUMN runs_git;
                 DROP TABLE variants;
                 DROP TABLE variant_groups;
                 DROP TABLE plan_steps;
                 DROP TABLE queue_sends;
                 DROP TABLE queue_runs;
                 DROP TABLE queue_tasks;
                 DROP TABLE queue_routines;
                 DROP TABLE queue_state;
                 DROP TABLE plan_seen;
                 ALTER TABLE trace_events DROP COLUMN fact;
                 ALTER TABLE sessions DROP COLUMN activity_fact;
                 ALTER TABLE sessions DROP COLUMN attention_fact;
                 ALTER TABLE sessions DROP COLUMN phone_wanted;
                 ALTER TABLE sessions DROP COLUMN phone_seen_at;
                 ALTER TABLE sessions DROP COLUMN rested_at;
                 ALTER TABLE sessions DROP COLUMN seen_at;
                 ALTER TABLE sessions DROP COLUMN guest;
                 ALTER TABLE sessions DROP COLUMN strangers;
                 DROP TRIGGER deleted_session_commit;
                 DROP TABLE session_commits;
                 DROP TRIGGER deleted_session_unsent;
                 DROP TABLE unsent;
                 DROP TRIGGER deleted_session;
                 DROP TRIGGER deleted_session_event;
                 DROP TRIGGER deleted_session_activity;
                 DROP TRIGGER deleted_session_handoff;
                 DROP TABLE deleted_sessions;
                 DROP TABLE forge_prs;
                 DROP TABLE forge_watch;
                 DROP TABLE forge_repairs;
                 DROP TABLE issue_links;
                 DROP TABLE copy_ports;",
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO projects \
                 (id, name, root, stack, surfaces, max_slots, created_at, updated_at, position) \
                 VALUES (?1, ?2, ?3, NULL, '[]', 3, ?4, ?4, 0)",
                params![
                    copy.id.to_string(),
                    copy.name,
                    "/work/ledger",
                    at(5).timestamp_millis()
                ],
            )
            .unwrap();
        connection.pragma_update(None, "user_version", 4).unwrap();
    }

    let store = Store::open(&path).unwrap();

    assert_eq!(store.schema_version().unwrap(), 22);
    assert_eq!(names(&store), ["ledger", "atlas"]);
    let moved = store.session(on_copy.id).unwrap().unwrap();
    assert_eq!(moved.project_id, Some(oldest.id));
    assert!(matches!(
        store.upsert_project(&copy),
        Err(StoreError::RootTaken { .. })
    ));
}
