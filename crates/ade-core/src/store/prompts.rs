use rusqlite::params;

use super::Store;
use super::codec::bounded;
use super::details::row;
use crate::error::StoreError;
use crate::ids::SessionId;
use crate::trace::{TraceEvent, TracePayload};

const LAST_OF_A_SESSION: &str =
    "WHERE session_id = ?1 AND kind = 'prompt' ORDER BY started_at DESC, id DESC LIMIT ?2";

fn text_of(event: TraceEvent) -> String {
    match event.payload {
        TracePayload::Text { text } => text,
        _ => event.summary,
    }
}

impl Store {
    pub fn prompts_of(&self, session: SessionId, most: usize) -> Result<Vec<String>, StoreError> {
        let connection = self.lock()?;
        let asked = params![session.to_string(), bounded(most)];
        let told = row::events(&connection, LAST_OF_A_SESSION, asked)?;
        Ok(told.into_iter().map(text_of).collect())
    }
}
