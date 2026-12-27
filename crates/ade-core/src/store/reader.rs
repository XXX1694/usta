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

pub(super) fn beside(file: &Path) -> Option<Connection> {
    let reader = opened(file);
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

    pub(super) fn reads_beside(&self, file: &Path) -> Result<(), StoreError> {
        let mut reader = self.reader.lock().map_err(|_| StoreError::Poisoned)?;
        *reader = beside(file);
        Ok(())
    }

    pub(super) fn reads_no_more(&self) -> Result<(), StoreError> {
        let mut reader = self.reader.lock().map_err(|_| StoreError::Poisoned)?;
        *reader = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_reads_cannot_write() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        let store = Store::open(&file).unwrap();
        let reader = store.reader.lock().unwrap();
        let reader = reader.as_ref().unwrap();
        let refused = reader.execute_batch("DELETE FROM sessions").unwrap_err();
        let code = refused.sqlite_error_code();
        assert_eq!(code, Some(rusqlite::ErrorCode::ReadOnly), "{refused}");
        let held = Store::open_in_memory().unwrap();
        assert!(held.reader.lock().unwrap().is_none(), "memory has one door");
    }
}
