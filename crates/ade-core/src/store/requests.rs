use chrono::Utc;
use rusqlite::params;

use super::Store;
use super::codec::millis;
use crate::error::StoreError;

const FORGET_PERMISSIONS: &str = "UPDATE trace_events \
     SET payload = json_set(json_remove(payload, '$.asked'), '$.decision', 'cancelled'), \
     finished_at = COALESCE(finished_at, ?1) \
     WHERE kind = 'permission' AND json_extract(payload, '$.decision') IS NULL";
const FORGET_QUESTIONS: &str = "UPDATE trace_events \
     SET payload = json_set(payload, '$.answer', 'skipped'), \
     finished_at = COALESCE(finished_at, ?1) \
     WHERE kind = 'question' AND json_extract(payload, '$.answer') IS NULL";

impl Store {
    pub fn close_requests(&self) -> Result<usize, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let at = millis(Utc::now());
        let closed = transaction.execute(FORGET_PERMISSIONS, params![at])?
            + transaction.execute(FORGET_QUESTIONS, params![at])?;
        transaction.commit()?;
        Ok(closed)
    }
}
