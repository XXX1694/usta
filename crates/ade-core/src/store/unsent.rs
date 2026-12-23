use std::collections::HashMap;

use rusqlite::params;

use super::Store;
use super::codec::parse_id;
use crate::error::StoreError;
use crate::ids::SessionId;
use crate::unsent::Unsent;

impl Store {
    pub fn keep_unsent(&self, session: SessionId, unsent: &Unsent) -> Result<(), StoreError> {
        let connection = self.lock()?;
        let id = session.to_string();
        if unsent.is_empty() {
            connection.execute("DELETE FROM unsent WHERE session_id = ?1", params![id])?;
            return Ok(());
        }
        connection.execute(
            "INSERT INTO unsent (session_id, body) VALUES (?1, ?2) \
             ON CONFLICT (session_id) DO UPDATE SET body = excluded.body",
            params![id, serde_json::to_string(unsent)?],
        )?;
        Ok(())
    }

    pub fn unsent(&self) -> Result<HashMap<SessionId, Unsent>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare("SELECT session_id, body FROM unsent")?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter()
            .map(|(id, body)| {
                Ok((
                    parse_id("unsent.session_id", &id)?,
                    serde_json::from_str(&body)?,
                ))
            })
            .collect()
    }
}
