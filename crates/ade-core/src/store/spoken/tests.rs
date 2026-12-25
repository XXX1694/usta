use std::path::Path;

use super::*;
use crate::bus::BusEvent;
use crate::session::{Stage, TaskSession};
use crate::store::Store;
use crate::store::migrations::of_the_past;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

const BEFORE_THE_INDEX: usize = 12;

fn said(session: &TaskSession, text: &str) -> TraceEvent {
    let event = TraceEvent::new(session.id, Stage::Direct, "claude", TraceKind::Prompt, text);
    event.with_payload(TracePayload::Text {
        text: text.to_owned(),
    })
}

fn told_before_the_index(file: &Path, sessions: usize, each: usize) -> Vec<TaskSession> {
    let old = of_the_past(file, BEFORE_THE_INDEX);
    let sessions: Vec<TaskSession> = (0..sessions)
        .map(|at| TaskSession::new(format!("Talk {at}"), "", "/work/harbor_app"))
        .collect();
    for (place, session) in sessions.iter().enumerate() {
        old.execute(
            "INSERT INTO sessions (id, title, prompt, project_root, stage, agent_status,
             gate_status, permission_mode, diff_added, diff_removed, diff_files, created_at,
             updated_at) VALUES (?1, ?2, '', '/work', 'direct', 'done', 'not_run', 'default',
             0, 0, 0, 1, ?3)",
            rusqlite::params![session.id.to_string(), session.title, place as i64],
        )
        .unwrap();
        for at in 0..each {
            let event = said(session, &format!("Boat number{at} of talk{place}"));
            let payload = serde_json::to_string(&event.payload).unwrap();
            old.execute(
                "INSERT INTO trace_events (id, session_id, stage, agent, kind, summary, payload,
                 started_at, level) VALUES (?1, ?2, 'direct', 'claude', 'prompt', 'Boat', ?3, ?4,
                 'task')",
                rusqlite::params![
                    event.id.to_string(),
                    session.id.to_string(),
                    payload,
                    at as i64 / 2
                ],
            )
            .unwrap();
        }
    }
    sessions
}

#[test]
fn what_was_said_before_the_index_is_heard_a_page_at_a_time_the_newest_talk_first() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let sessions = told_before_the_index(&file, 3, 5);
    let store = Store::open(&file).unwrap();
    assert!(!store.hears_everything().unwrap());
    assert!(store.find_spoken("boat", 10).unwrap().is_empty());

    let mut hearing = Hearing::default();
    for _ in 0..3 {
        assert!(store.hear_older(&mut hearing, 2).unwrap());
    }
    let first = store.find_spoken("boat", 10).unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].session, sessions[2].id);

    drop(store);
    let store = Store::open(&file).unwrap();
    let mut hearing = Hearing::default();
    while store.hear_older(&mut hearing, 2).unwrap() {}
    assert!(store.hears_everything().unwrap());
    assert_eq!(
        hearing.events, 10,
        "a talk that was heard is not heard twice"
    );
    assert_eq!(store.find_spoken("boat", 10).unwrap().len(), 3);
    for at in 0..5 {
        assert_eq!(
            store.find_spoken(&format!("number{at}"), 10).unwrap().len(),
            3
        );
    }
}

#[test]
fn a_new_talk_is_heard_at_once_and_never_waits_for_the_old_ones() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    told_before_the_index(&file, 1, 3);
    let store = Store::open(&file).unwrap();
    let new = TaskSession::new("New talk", "", "/work/harbor_app");
    let event = said(&new, "A boat today");
    store
        .record(&[
            BusEvent::Session(new.clone().into()),
            BusEvent::Trace(event.into()),
        ])
        .unwrap();
    let found = store.find_spoken("boat", 10).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].session, new.id);
    let mut hearing = Hearing::default();
    while store.hear_older(&mut hearing, 10).unwrap() {}
    assert_eq!(hearing.events, 3, "only what is old is read again");
}

#[test]
fn an_event_that_cannot_be_read_is_passed_over() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    told_before_the_index(&file, 1, 4);
    let raw = rusqlite::Connection::open(&file).unwrap();
    raw.execute(
        "UPDATE trace_events SET payload = x'09' WHERE id IN
         (SELECT id FROM trace_events ORDER BY started_at, id LIMIT 2)",
        [],
    )
    .unwrap();
    drop(raw);
    let store = Store::open(&file).unwrap();
    let mut hearing = Hearing::default();
    while store.hear_older(&mut hearing, 2).unwrap() {}
    assert_eq!(hearing.events, 2);
    assert_eq!(store.find_spoken("boat", 10).unwrap().len(), 1);
}

#[test]
fn the_words_of_a_deleted_talk_leave_the_index() {
    let store = Store::open_in_memory().unwrap();
    let session = TaskSession::new("Talk", "", "/work/harbor_app");
    let event = said(&session, "A boat today");
    let events = [
        BusEvent::Session(session.clone().into()),
        BusEvent::Trace(event.into()),
    ];
    store.record(&events).unwrap();
    store.delete_session(session.id).unwrap();
    let connection = store.lock().unwrap();
    let left = |table: &str| {
        let asked = format!("SELECT COUNT(*) FROM {table}");
        let left: i64 = connection.query_row(&asked, [], |row| row.get(0)).unwrap();
        left
    };
    assert_eq!(left("heard_events"), 0);
    assert_eq!(left("heard_words_docsize"), 0);
}
