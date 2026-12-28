use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use super::Store;
use crate::error::StoreError;

fn opened(file: &Path) -> Result<Connection, StoreError> {
    let only_reads = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let reader = Connection::open_with_flags(file, only_reads)?;
    reader.pragma_update(None, "query_only", true)?;
    Ok(reader)
}

pub(super) fn beside(writer: &Connection) -> Option<Connection> {
    let file = writer.path().filter(|file| !file.is_empty())?;
    let reader = opened(Path::new(file));
    if let Err(error) = &reader {
        tracing::warn!(%error, "a chat is read through the connection that writes");
    }
    reader.ok()
}

impl Store {
    pub(super) fn reads<T>(
        &self,
        read: impl FnOnce(&Connection) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        {
            let reader = self.reader.lock().map_err(|_| StoreError::Poisoned)?;
            if let Some(reader) = reader.as_ref() {
                let at_one_moment = reader.unchecked_transaction()?;
                return read(&at_one_moment);
            }
        }
        read(&*self.lock()?)
    }

    pub(super) fn reads_beside(&self, writer: &Connection) -> Result<(), StoreError> {
        let mut reader = self.reader.lock().map_err(|_| StoreError::Poisoned)?;
        *reader = beside(writer);
        Ok(())
    }

    pub(super) fn reads_no_more(&self) -> Result<(), StoreError> {
        let mut reader = self.reader.lock().map_err(|_| StoreError::Poisoned)?;
        *reader = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
