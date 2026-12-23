mod activity;
mod aside;
mod codec;
mod handoff;
mod made;
mod manage;
mod migrations;
mod project;
mod renew;
mod requests;
mod session;
mod trace;
mod unsent;

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::bus::BusEvent;
use crate::error::StoreError;
use crate::project::Project;

pub use aside::set_aside;
pub use manage::{EarlierCount, EarlierTitle};
pub use project::projects_left_in;
pub use renew::{Held, left_aside, renew};

#[derive(Debug)]
pub struct Store {
    connection: Mutex<Connection>,
    not_open: Mutex<Option<PathBuf>>,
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

impl Store {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Connection::open(path)
            .map_err(StoreError::from)
            .and_then(Self::prepare)
            .map_err(|error| naming(path, error))
    }

    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::prepare(Connection::open_in_memory()?)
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
                BusEvent::Trace(event) => trace::upsert(&transaction, event)?,
                BusEvent::Session(session) => session::upsert(&transaction, session)?,
                BusEvent::Handoff(packet) => handoff::insert(&transaction, packet)?,
                BusEvent::Project(project) => keep_project(&transaction, project)?,
                BusEvent::ProjectRemoved(id) => project::remove(&transaction, *id)?,
                BusEvent::Activity(item) => activity::upsert(&transaction, item)?,
                BusEvent::SessionDeleted(id) => manage::delete(&transaction, *id)?,
                BusEvent::Reply(_)
                | BusEvent::Checkpoint(..)
                | BusEvent::GoBack(_)
                | BusEvent::Proof(_)
                | BusEvent::AgentSpent(..) => {}
            }
        }
        transaction.commit()?;
        Ok(())
    }

    fn prepare(connection: Connection) -> Result<Self, StoreError> {
        Ok(Self {
            connection: Mutex::new(Self::ready(connection)?),
            not_open: Mutex::new(None),
        })
    }

    fn ready(mut connection: Connection) -> Result<Connection, StoreError> {
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", true)?;
        migrations::migrate(&mut connection)?;
        Ok(connection)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        let mut connection = self.connection.lock().map_err(|_| StoreError::Poisoned)?;
        let mut not_open = self.not_open.lock().map_err(|_| StoreError::Poisoned)?;
        if let Some(file) = not_open.as_deref() {
            *connection = Self::ready(Connection::open(file)?)?;
            *not_open = None;
        }
        Ok(connection)
    }
}
