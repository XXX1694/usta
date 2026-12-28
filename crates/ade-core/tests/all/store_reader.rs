use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_core::{
    Held, SessionId, Stage, Store, TaskSession, TraceEvent, TraceKind, go_back, prepare, set_aside,
    time,
};

const OLD: &str = "of the old history";
const NEW: &str = "of the new history";

struct History {
    folder: tempfile::TempDir,
    file: PathBuf,
    store: Arc<Store>,
    session: TaskSession,
}

fn said(session: SessionId, words: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Message, words).finished()
}

fn page_of(store: &Store, session: SessionId) -> Vec<String> {
    let last = store.last_page(session, 50).unwrap();
    let words = last.page.events.into_iter();
    words.map(|event| event.summary).collect()
}

fn with_a_chat() -> History {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let session = TaskSession::new("Old", "", "/work/shop");
    store.upsert_session(&session).unwrap();
    store.upsert_trace_event(&said(session.id, OLD)).unwrap();
    assert_eq!(page_of(&store, session.id), [OLD]);
    History {
        folder,
        file,
        store,
        session,
    }
}

impl History {
    fn page(&self) -> Vec<String> {
        page_of(&self.store, self.session.id)
    }

    fn is_another_one_now(&self) {
        assert!(self.page().is_empty(), "the page is of the file that left");
        self.store.upsert_session(&self.session).unwrap();
        let new = said(self.session.id, NEW);
        self.store.upsert_trace_event(&new).unwrap();
        assert_eq!(self.page(), [NEW]);
    }
}

#[test]
fn a_history_without_a_file_is_read_through_the_one_connection_it_has() {
    let store = Store::open(Path::new("")).unwrap();
    let session = TaskSession::new("Old", "", "/work/shop");
    store.upsert_session(&session).unwrap();
    store.upsert_trace_event(&said(session.id, OLD)).unwrap();
    assert_eq!(page_of(&store, session.id), [OLD]);
}

#[test]
fn a_history_begun_anew_at_work_is_read_and_not_the_one_that_left() {
    let history = with_a_chat();
    let kept = history
        .store
        .renew(&history.file, Held::default(), time::now());
    let kept = kept.unwrap();
    let log = PathBuf::from(format!("{}-wal", kept.display()));
    assert!(!log.exists(), "all of the old one stands in its one file");
    assert_eq!(
        page_of(&Store::open(&kept).unwrap(), history.session.id),
        [OLD]
    );
    history.is_another_one_now();
}

#[test]
fn a_history_another_one_prepared_is_read_once_it_stands_in_its_place() {
    let history = with_a_chat();
    prepare(&history.file, &Held::default()).unwrap();
    assert_eq!(history.page(), [OLD], "nothing is in its place yet");
    history
        .store
        .change_over(&history.file, time::now())
        .unwrap();
    history.is_another_one_now();
}

#[test]
fn a_history_that_went_back_to_a_copy_is_read_from_the_copy() {
    let history = with_a_chat();
    let copy = history.folder.path().join("copy.db");
    {
        let earlier = Store::open(&copy).unwrap();
        earlier.upsert_session(&history.session).unwrap();
        let then = said(history.session.id, "of the copy");
        earlier.upsert_trace_event(&then).unwrap();
    }
    go_back(&history.file, &copy, time::now()).unwrap();
    history.store.read_anew(&history.file).unwrap();
    assert_eq!(history.page(), ["of the copy"]);
}

#[test]
fn a_history_that_was_set_aside_is_not_read_any_more() {
    let history = with_a_chat();
    set_aside(&history.file, time::now()).unwrap();
    history.store.read_anew(&history.file).unwrap();
    history.is_another_one_now();
}

#[test]
fn a_history_that_does_not_open_is_not_read_from_the_file_that_left() {
    let history = with_a_chat();
    set_aside(&history.file, time::now()).unwrap();
    fs::write(&history.file, "no history, only some words".repeat(40)).unwrap();
    assert!(history.store.read_anew(&history.file).is_err());
    let page = history.store.last_page(history.session.id, 50);
    assert!(page.is_err(), "the page is of the file that left");
}

#[test]
fn a_history_that_is_closed_leaves_one_file_and_no_log_beside_it() {
    let history = with_a_chat();
    let log = history.folder.path().join("usta.db-wal");
    assert!(log.exists(), "while it is open the log is there");
    let History { store, .. } = history;
    drop(store);
    assert!(!log.exists(), "whoever only reads has left first");
}
