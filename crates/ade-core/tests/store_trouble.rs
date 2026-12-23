#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, EventBus, Held, Project, Stage, Store, StoreTrouble, TaskSession, TraceEvent,
    TraceKind, Unsent, left_aside, projects_left_in, renew, set_aside, spawn_recorder, time,
};
use rusqlite::Connection;

fn trouble_of(file: &std::path::Path) -> StoreTrouble {
    Store::open(file).unwrap_err().trouble()
}

#[test]
fn a_store_that_cannot_be_opened_says_why() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    fs::write(
        &file,
        "this is not a database, only some words in a file".repeat(40),
    )
    .unwrap();
    assert_eq!(trouble_of(&file), StoreTrouble::Damaged);

    let newer = folder.path().join("newer.db");
    Store::open(&newer).unwrap();
    let connection = Connection::open(&newer).unwrap();
    connection
        .pragma_update(None, "user_version", 9_999)
        .unwrap();
    drop(connection);
    assert_eq!(trouble_of(&newer), StoreTrouble::Newer);

    assert_eq!(
        trouble_of(&folder.path().join("nowhere/usta.db")),
        StoreTrouble::Closed
    );
    assert!(StoreTrouble::Closed.may_pass() && !StoreTrouble::Damaged.may_pass());
}

#[test]
fn a_damaged_store_is_kept_under_its_day_and_never_replaces_another() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let now = time::now();
    let mut kept = Vec::new();
    for text in ["first", "second"] {
        fs::write(&file, text).unwrap();
        fs::write(folder.path().join("usta.db-wal"), format!("{text} log")).unwrap();
        kept.push(set_aside(&file, now).unwrap());
        assert!(!file.exists() && !folder.path().join("usta.db-wal").exists());
    }
    assert_eq!(fs::read_to_string(&kept[0]).unwrap(), "first");
    assert_eq!(fs::read_to_string(&kept[1]).unwrap(), "second");
    let log = format!("{}-wal", kept[1].display());
    assert_eq!(fs::read_to_string(log).unwrap(), "second log");
    let name = kept[1].file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        name.starts_with("usta-20") && name.ends_with("-2.db"),
        "{name}"
    );
    Store::open(&file).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_recorder_says_when_it_cannot_write_and_when_it_can_again() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let bus = EventBus::new(64);
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let mut outage = recorder.outage();
    assert_eq!(*outage.borrow(), None);

    let holder = Connection::open(&file).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let project = Project::new("shop", "/work/shop");
    bus.publish(BusEvent::Project(Arc::new(project.clone())));
    let patience = Duration::from_secs(20);
    let told = tokio::time::timeout(patience, outage.wait_for(Option::is_some));
    assert_eq!(*told.await.unwrap().unwrap(), Some(StoreTrouble::Busy));

    holder.execute_batch("ROLLBACK").unwrap();
    let over = tokio::time::timeout(patience, outage.wait_for(Option::is_none));
    over.await.unwrap().unwrap();
    assert_eq!(store.projects().unwrap(), [project]);
}

#[test]
fn the_projects_of_a_newer_or_hurt_store_can_still_be_read() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let shop = Project::new("shop", "/work/shop");
    Store::open(&file).unwrap().upsert_project(&shop).unwrap();
    let connection = Connection::open(&file).unwrap();
    connection
        .execute_batch("DROP TABLE sessions; ALTER TABLE projects ADD COLUMN colour TEXT;")
        .unwrap();
    connection
        .pragma_update(None, "user_version", 9_999)
        .unwrap();
    drop(connection);
    assert_eq!(projects_left_in(&file), [shop]);

    fs::write(&file, "nothing left").unwrap();
    assert!(projects_left_in(&file).is_empty());
    assert!(projects_left_in(&folder.path().join("missing.db")).is_empty());
}

fn words(file: &std::path::Path) -> String {
    fs::read_to_string(file).unwrap()
}

#[test]
fn a_new_history_that_cannot_be_written_leaves_the_old_one_where_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    fs::write(&file, "nothing but words").unwrap();
    fs::create_dir(folder.path().join("usta.db-new")).unwrap();
    assert!(renew(&file, time::now()).is_err());
    assert_eq!(words(&file), "nothing but words");
    assert_eq!(left_aside(&file), None);

    fs::remove_dir(folder.path().join("usta.db-new")).unwrap();
    fs::write(folder.path().join("usta.db-new"), "left by a kill").unwrap();
    let kept = renew(&file, time::now()).unwrap();
    assert_eq!(words(&kept), "nothing but words");
    Store::open(&file).unwrap();
}

#[test]
fn where_the_old_history_is_can_still_be_said_after_a_kill() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let shop = Project::new("shop", "/work/shop");
    Store::open(&file).unwrap().upsert_project(&shop).unwrap();
    let kept = renew(&file, time::now()).unwrap();
    assert_eq!(Store::open(&file).unwrap().projects().unwrap(), [shop]);
    assert_eq!(left_aside(&file), Some(kept));
    assert_eq!(left_aside(&file), None, "it is said once");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_history_damaged_at_work_is_changed_under_the_hands_of_those_who_write() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let shop = Project::new("shop", "/work/shop");
    let session = TaskSession::new("Fix the total", "prompt", "/work/shop").with_project(shop.id);
    let events = vec![
        BusEvent::Project(Arc::new(shop.clone())),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    store.record(&events).unwrap();
    let unsent = Unsent {
        text: "half a word".to_owned(),
        ..Unsent::default()
    };
    store.keep_unsent(session.id, &unsent).unwrap();
    let bus = EventBus::new(64);
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let mut outage = recorder.outage();
    Connection::open(&file)
        .unwrap()
        .execute_batch(
            "PRAGMA writable_schema = ON; \
             UPDATE sqlite_master SET rootpage = 99999 WHERE name = 'trace_events'; \
             PRAGMA schema_version = 4242;",
        )
        .unwrap();
    let meanwhile = TraceEvent::new(
        session.id,
        Stage::Direct,
        "claude",
        TraceKind::Prompt,
        "written meanwhile",
    );
    bus.publish(BusEvent::Trace(Arc::new(meanwhile)));
    let patience = Duration::from_secs(20);
    let told = tokio::time::timeout(patience, outage.wait_for(Option::is_some));
    assert_eq!(*told.await.unwrap().unwrap(), Some(StoreTrouble::Damaged));

    let held = Held {
        events,
        unsent: [(session.id, unsent.clone())].into(),
    };
    let (changing, place) = (Arc::clone(&store), file.clone());
    let changed =
        tokio::task::spawn_blocking(move || changing.renew(&place, held, time::now())).await;
    let kept = changed.unwrap().unwrap();

    let over = tokio::time::timeout(patience, outage.wait_for(Option::is_none));
    over.await.unwrap().unwrap();
    assert!(kept.exists() && kept != file);
    let fresh = Store::open(&file).unwrap();
    assert_eq!(fresh.trace_events(session.id).unwrap().len(), 1);
    let known = fresh.session(session.id).unwrap().unwrap();
    assert_eq!(known.title, "Fix the total");
    assert_eq!(fresh.unsent().unwrap().get(&session.id), Some(&unsent));
    assert_eq!(fresh.projects().unwrap(), [shop]);
}
