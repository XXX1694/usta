use std::path::PathBuf;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use rusqlite::MAIN_DB;

use super::*;
use crate::ids::SessionId;
use crate::session::{Stage, TaskSession};
use crate::store::Held;
use crate::time;
use crate::trace::{TraceEvent, TraceKind};

const OLD: &str = "before the other one came";
const NEW: &str = "while the other one holds the file";

struct History {
    _folder: tempfile::TempDir,
    file: PathBuf,
    store: Arc<Store>,
    session: TaskSession,
}

struct Waiting {
    holder: Connection,
    writes: JoinHandle<Result<(), StoreError>>,
}

fn said(session: SessionId, words: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Direct, "claude", TraceKind::Message, words).finished()
}

fn opened() -> History {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let history = History {
        _folder: folder,
        file,
        store,
        session: TaskSession::new("One", "", "/work/shop"),
    };
    history.has_a_chat();
    history
}

impl History {
    fn has_a_chat(&self) {
        self.store.upsert_session(&self.session).unwrap();
        let old = said(self.session.id, OLD);
        self.store.upsert_trace_event(&old).unwrap();
    }

    fn page(&self) -> Vec<String> {
        let last = self.store.last_page(self.session.id, 50).unwrap();
        let words = last.page.events.into_iter();
        words.map(|event| event.summary).collect()
    }

    fn a_write_stands_at_the_lock_of_another(&self) -> Waiting {
        let holder = Connection::open(&self.file).unwrap();
        holder.execute_batch("BEGIN IMMEDIATE").unwrap();
        let (store, session) = (Arc::clone(&self.store), self.session.id);
        let writes = thread::spawn(move || store.upsert_trace_event(&said(session, NEW)));
        while self.store.connection.try_lock().is_ok() {
            assert!(!writes.is_finished(), "the write did not wait at the lock");
            thread::yield_now();
        }
        Waiting { holder, writes }
    }

    fn opens_its_chat_before_the_write_goes_on(&self) {
        let waiting = self.a_write_stands_at_the_lock_of_another();
        let page = self.page();
        waiting.holder.execute_batch("ROLLBACK").unwrap();
        let written = waiting.writes.join().unwrap();
        assert!(written.is_ok(), "the page came after the write gave up");
        assert_eq!(page, [OLD]);
        assert_eq!(self.page(), [OLD, NEW]);
    }
}

fn reader_of(store: &Store) -> std::sync::MutexGuard<'_, Option<Connection>> {
    store.reader.lock().unwrap()
}

#[test]
fn a_chat_opens_while_a_write_waits_for_another_program() {
    opened().opens_its_chat_before_the_write_goes_on();
}

#[test]
fn a_chat_of_a_history_begun_anew_opens_while_a_write_waits() {
    let history = opened();
    let renewed = history
        .store
        .renew(&history.file, Held::default(), time::now());
    renewed.unwrap();
    history.has_a_chat();
    history.opens_its_chat_before_the_write_goes_on();
}

#[test]
fn a_chat_of_a_history_read_anew_opens_while_a_write_waits() {
    let history = opened();
    history.store.read_anew(&history.file).unwrap();
    history.opens_its_chat_before_the_write_goes_on();
}

#[test]
fn the_reader_is_opened_for_reading_only() {
    let history = opened();
    let reader = reader_of(&history.store);
    let reader = reader.as_ref().unwrap();
    assert!(reader.is_readonly(MAIN_DB).unwrap());
}

#[test]
fn the_reader_is_told_to_change_nothing() {
    let history = opened();
    let reader = reader_of(&history.store);
    let reader = reader.as_ref().unwrap();
    let told: i64 = reader
        .pragma_query_value(None, "query_only", |row| row.get(0))
        .unwrap();
    assert_eq!(told, 1);
    let refused = reader.execute_batch("DELETE FROM sessions").unwrap_err();
    let code = refused.sqlite_error_code();
    assert_eq!(code, Some(rusqlite::ErrorCode::ReadOnly), "{refused}");
}

#[test]
fn a_history_without_a_file_has_no_reader() {
    let held = Store::open_in_memory().unwrap();
    assert!(reader_of(&held).is_none(), "memory has one door");
    for no_file in [":memory:", ""] {
        let writer = Connection::open(no_file).unwrap();
        assert!(
            beside(&writer).is_none(),
            "{no_file:?} is another, empty one"
        );
    }
}
