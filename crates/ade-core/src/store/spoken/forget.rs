use std::sync::Arc;

use rusqlite::Connection;
use tokio::sync::Notify;

use crate::error::StoreError;
use crate::store::Store;

const MARKS_OF_THE_DELETED: &str =
    "SELECT EXISTS (SELECT 1 FROM heard_words_data WHERE id >= 65536 << 37)";
const MERGE: &str = "INSERT INTO heard_words (heard_words, rank) VALUES ('merge', ?1)";

fn holds_the_deleted(connection: &Connection) -> Result<bool, StoreError> {
    let mut asked = connection.prepare_cached(MARKS_OF_THE_DELETED)?;
    Ok(asked.query_row([], |row| row.get(0))?)
}

impl Store {
    pub fn deletions(&self) -> Arc<Notify> {
        Arc::clone(&self.deletions)
    }

    pub fn holds_words_of_the_deleted(&self) -> Result<bool, StoreError> {
        let connection = self.lock()?;
        holds_the_deleted(&connection)
    }

    pub fn forget_the_deleted(&self, pages: u16) -> Result<bool, StoreError> {
        if self.hurry.is_leaving() {
            return Ok(false);
        }
        let connection = self.lock()?;
        if !holds_the_deleted(&connection)? {
            return Ok(false);
        }
        let before = connection.total_changes();
        connection
            .prepare_cached(MERGE)?
            .execute([-i64::from(pages)])?;
        Ok(connection.total_changes() - before >= 2)
    }
}
