mod activity;
mod codec;
mod handoff;
mod migrations;
mod project;
mod session;
mod trace;

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

use crate::bus::BusEvent;
use crate::error::StoreError;

#[derive(Debug)]
pub struct Store {
    connection: Mutex<Connection>,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        Self::prepare(Connection::open(path)?)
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
                BusEvent::Project(project) => project::upsert(&transaction, project)?,
                BusEvent::ProjectRemoved(id) => project::remove(&transaction, *id)?,
                BusEvent::Activity(item) => activity::upsert(&transaction, item)?,
                BusEvent::Reply(_) => {}
            }
        }
        transaction.commit()?;
        Ok(())
    }

    fn prepare(mut connection: Connection) -> Result<Self, StoreError> {
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", true)?;
        migrations::migrate(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        self.connection.lock().map_err(|_| StoreError::Poisoned)
    }
}
