mod activity;
mod aside;
mod asks;
mod codec;
mod copies;
mod details;
mod forge;
mod fork;
mod hurry;
mod line;
mod made;
mod manage;
mod migrations;
mod pages;
mod ports;
mod project;
mod prompts;
mod queue;
mod reader;
mod renew;
mod repair;
mod requests;
mod session;
mod spending;
mod spoken;
mod trace;
mod unsent;
mod variants;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use rusqlite::{Connection, ErrorCode};
use tokio::sync::Notify;

use crate::bus::BusEvent;
use crate::disk;
use crate::error::StoreError;
use crate::project::Project;
use crate::time;

pub use aside::set_aside;
use aside::{BESIDE, with};
pub use asks::StoreAsk;
pub use copies::{Since, StoreCopy, WayBack, way_back};
pub use details::{Packing, StoreSize};
use hurry::Hurry;
pub use manage::{EarlierCount, EarlierTitle};
pub use pages::{LastPage, Page, PageMark};
pub use project::projects_left_in;
pub use renew::{Held, go_back, left_aside, prepare, renew};
pub use spoken::{Excerpt, Hearing, Spoken};

const WAITS_FOR_THE_OTHERS: Duration = Duration::from_secs(5);
const LOOKS_AGAIN_AFTER: Duration = Duration::from_millis(10);

#[derive(Debug)]
pub struct Store {
    reader: Mutex<Option<Connection>>,
    connection: Mutex<Connection>,
    not_open: Mutex<Option<PathBuf>>,
    hurry: Hurry,
    deletions: Arc<Notify>,
}

fn keep_project(connection: &Connection, project: &Project) -> Result<(), StoreError> {
    match project::upsert(connection, project) {
        Err(StoreError::RootTaken { root, owner }) => {
            tracing::warn!(%root, %owner, project = %project.id, "project not stored: its folder belongs to another project");
            Ok(())
        }
        other => other,
    }
}

fn naming(path: &Path, error: StoreError) -> StoreError {
    let StoreError::Sqlite(rusqlite::Error::SqliteFailure(code, said)) = error else {
        return error;
    };
    let path = path.display().to_string();
    let said = said.unwrap_or_else(|| code.to_string());
    let said = if said.contains(&path) {
        said
    } else {
        format!("{path}: {said}")
    };
    StoreError::Sqlite(rusqlite::Error::SqliteFailure(code, Some(said)))
}

fn keep_to_the_person(file: &Path) {
    let closed = disk::create_own_file(file).and_then(|()| {
        let beside = BESIDE.map(|last| with(file, last));
        let mut there = beside.iter().filter(|file| file.exists());
        there.try_for_each(|file| disk::close_file(file))
    });
    if let Err(error) = closed {
        tracing::warn!(%error, "the history could not be closed to the others on this Mac");
    }
}

fn opened(file: &Path) -> Result<Connection, StoreError> {
    keep_to_the_person(file);
    dressed(Connection::open(file)?)
}

fn once_the_others_let(change: impl Fn() -> rusqlite::Result<()>) -> rusqlite::Result<()> {
    let begun = Instant::now();
    loop {
        match change() {
            Err(error)
                if error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                    && begun.elapsed() < WAITS_FOR_THE_OTHERS =>
            {
                thread::sleep(LOOKS_AGAIN_AFTER);
            }
            done => return done,
        }
    }
}

fn dressed(connection: Connection) -> Result<Connection, StoreError> {
    once_the_others_let(|| connection.pragma_update(None, "journal_mode", "WAL"))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    connection.pragma_update(None, "secure_delete", true)?;
    Ok(connection)
}

fn updated(file: &Path, copy_begins: &mut dyn FnMut()) -> Result<Connection, StoreError> {
    let connection = opened(file)?;
    let mut connection = copies::before_the_update(connection, file, time::now(), copy_begins)?;
    migrations::migrate(&mut connection)?;
    Ok(connection)
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::open_telling(path, &mut || {})
    }

    pub fn open_telling(path: &Path, copy_begins: &mut dyn FnMut()) -> Result<Self, StoreError> {
        updated(path, copy_begins)
            .map(|connection| Self::beside(connection, path))
            .map_err(|error| naming(path, error))
    }

    pub fn open_at_a_host(path: &Path) -> Result<Self, StoreError> {
        let opened = opened(path).and_then(|connection| {
            migrations::is_of_now(&connection)?;
            Ok(Self::beside(connection, path))
        });
        opened.map_err(|error| naming(path, error))
    }

    fn open_without_a_copy(path: &Path) -> Result<Self, StoreError> {
        let mut connection = opened(path)?;
        migrations::migrate(&mut connection)?;
        Ok(Self::on(connection))
    }

    fn beside(connection: Connection, file: &Path) -> Self {
        Self {
            reader: Mutex::new(reader::beside(file)),
            ..Self::on(connection)
        }
    }

    fn on(connection: Connection) -> Self {
        Self {
            reader: Mutex::new(None),
            connection: Mutex::new(connection),
            not_open: Mutex::new(None),
            hurry: Hurry::default(),
            deletions: Arc::default(),
        }
    }

    pub fn open_in_memory() -> Result<Self, StoreError> {
        let mut connection = dressed(Connection::open_in_memory()?)?;
        migrations::migrate(&mut connection)?;
        Ok(Self::on(connection))
    }

    pub fn tidies_no_more(&self) {
        self.hurry.leave();
    }

    pub fn schema_version(&self) -> Result<u32, StoreError> {
        let connection = self.lock()?;
        migrations::current_version(&connection)
    }

    pub fn record(&self, events: &[BusEvent]) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        for event in events {
            match event {
                BusEvent::Trace(event) => details::row::upsert(&transaction, event)?,
                BusEvent::Session(session) => session::upsert(&transaction, session)?,
                BusEvent::Project(project) => keep_project(&transaction, project)?,
                BusEvent::ProjectRemoved(id) => project::remove(&transaction, *id)?,
                BusEvent::Activity(item) => activity::upsert(&transaction, item)?,
                BusEvent::SessionDeleted(id) => manage::delete(&transaction, *id)?,
                BusEvent::Reply(_)
                | BusEvent::Checkpoint(..)
                | BusEvent::GoBack(_)
                | BusEvent::Guest(_)
                | BusEvent::Proof(_)
                | BusEvent::AgentSpent(..)
                | BusEvent::Whisper(..)
                | BusEvent::Forge(..)
                | BusEvent::Mends(..)
                | BusEvent::Mending(..)
                | BusEvent::Change(..)
                | BusEvent::QueueTask(_)
                | BusEvent::QueueTaskRemoved(_)
                | BusEvent::QueueState(_)
                | BusEvent::QueueMorning(_)
                | BusEvent::Variants(_)
                | BusEvent::VariantsGone(_)
                | BusEvent::QueueRoutine(_)
                | BusEvent::QueueRoutineRemoved(_) => {}
            }
        }
        transaction.commit()?;
        let deletes = |event: &BusEvent| {
            matches!(
                event,
                BusEvent::ProjectRemoved(_) | BusEvent::SessionDeleted(_)
            )
        };
        if events.iter().any(deletes) {
            self.has_forgotten(&connection);
        }
        Ok(())
    }

    fn has_forgotten(&self, connection: &Connection) {
        if let Err(error) = copies::forget_a_talk(connection, time::now()) {
            tracing::warn!(%error, "a copy of the history still holds a deleted talk");
        }
        self.deletions.notify_one();
    }

    pub fn forget_old_copies(&self) -> Result<(), StoreError> {
        Ok(copies::forget_the_old(&*self.lock()?, time::now())?)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        let mut connection = self.connection.lock().map_err(|_| StoreError::Poisoned)?;
        let mut not_open = self.not_open.lock().map_err(|_| StoreError::Poisoned)?;
        if let Some(file) = not_open.as_deref() {
            *connection = updated(file, &mut || {})?;
            self.reads_beside(file)?;
            *not_open = None;
        }
        Ok(connection)
    }
}
