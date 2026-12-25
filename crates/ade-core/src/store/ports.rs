use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension as _, params};

use super::Store;
use super::codec::millis;
use crate::error::StoreError;
use crate::time;

impl Store {
    pub fn ports_lent(&self) -> Result<Vec<(u16, PathBuf)>, StoreError> {
        let connection = self.lock()?;
        let mut statement =
            connection.prepare("SELECT first, copy FROM copy_ports ORDER BY first")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get(0)?, PathBuf::from(row.get::<_, String>(1)?)))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn lend_port(&self, copy: &Path, first: u16) -> Result<bool, StoreError> {
        let copy = copy.to_string_lossy();
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let holder: Option<String> = transaction
            .query_row(
                "SELECT copy FROM copy_ports WHERE first = ?1",
                params![first],
                |row| row.get(0),
            )
            .optional()?;
        if holder.is_some_and(|holder| holder != copy) {
            return Ok(false);
        }
        transaction.execute("DELETE FROM copy_ports WHERE copy = ?1", params![copy])?;
        transaction.execute(
            "INSERT INTO copy_ports (first, copy, since) VALUES (?1, ?2, ?3)",
            params![first, copy, millis(time::now())],
        )?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn free_port_of(&self, copy: &Path) -> Result<(), StoreError> {
        self.lock()?.execute(
            "DELETE FROM copy_ports WHERE copy = ?1",
            params![copy.to_string_lossy()],
        )?;
        Ok(())
    }
}
