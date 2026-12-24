use rusqlite::{Connection, Error, params};

use super::Store;
use super::codec::millis;
use super::trace::{COLUMNS, TraceRow};
use crate::error::StoreError;
use crate::trace::TraceEvent;

impl Store {
    pub fn close_requests(&self) -> Result<usize, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let left = left_open(&transaction)?;
        for event in &left {
            transaction.execute(
                "UPDATE trace_events SET payload = ?2, finished_at = ?3 WHERE id = ?1",
                params![
                    event.id.to_string(),
                    serde_json::to_string(&event.payload)?,
                    event.finished_at.map(millis),
                ],
            )?;
        }
        transaction.commit()?;
        Ok(left.len())
    }
}

fn left_open(connection: &Connection) -> Result<Vec<TraceEvent>, StoreError> {
    let mut asked = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM trace_events WHERE kind IN ('permission', 'question')"
    ))?;
    let mut left = Vec::new();
    for row in asked.query_map([], TraceRow::read)? {
        let event = match row {
            Err(Error::FromSqlConversionFailure(..)) => continue,
            row => row?.decode(),
        };
        if let Ok(event) = event
            && event.awaits_user()
        {
            left.push(event.settled());
        }
    }
    Ok(left)
}
