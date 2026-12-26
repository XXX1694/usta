use super::Store;
use super::details::row;
use crate::error::StoreError;
use crate::trace::TraceEvent;

const CARDS: &str = "WHERE kind IN ('permission', 'question')";

impl Store {
    pub fn close_requests(&self) -> Result<usize, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let left = row::legible_events(&transaction, CARDS, TraceEvent::is_left_open)?;
        let closed = left.len();
        for event in left {
            row::keep_settled(&transaction, &event.settled())?;
        }
        transaction.commit()?;
        Ok(closed)
    }
}
