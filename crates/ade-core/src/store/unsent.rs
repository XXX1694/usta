use std::collections::HashMap;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension as _, params};

use super::Store;
use super::codec::parse_id;
use crate::error::StoreError;
use crate::ids::SessionId;
use crate::unsent::{Going, Unsent};

fn read(connection: &Connection, session: SessionId) -> Result<Option<Unsent>, StoreError> {
    let sql = "SELECT body FROM unsent WHERE session_id = ?1";
    let body: Option<String> = connection
        .query_row(sql, params![session.to_string()], |row| row.get(0))
        .optional()?;
    Ok(body.as_deref().map(serde_json::from_str).transpose()?)
}

fn write(connection: &Connection, session: SessionId, unsent: &Unsent) -> Result<(), StoreError> {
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

impl Store {
    pub fn keep_unsent(&self, session: SessionId, unsent: &Unsent) -> Result<(), StoreError> {
        let connection = self.lock()?;
        let on_its_way = read(&connection, session)?.and_then(|known| known.going);
        let unsent = Unsent {
            going: unsent.going.clone().or(on_its_way),
            ..unsent.clone()
        };
        write(&connection, session, &unsent)
    }

    fn changes_unsent<T>(
        &self,
        session: SessionId,
        change: impl FnOnce(&mut Unsent) -> T,
    ) -> Result<Option<T>, StoreError> {
        let connection = self.lock()?;
        let Some(mut unsent) = read(&connection, session)? else {
            return Ok(None);
        };
        let changed = change(&mut unsent);
        write(&connection, session, &unsent)?;
        Ok(Some(changed))
    }

    pub fn message_sets_off(
        &self,
        session: SessionId,
        at: DateTime<Utc>,
    ) -> Result<Option<Going>, StoreError> {
        let going = self.changes_unsent(session, |unsent| unsent.sets_off(at))?;
        Ok(going.flatten())
    }

    pub fn message_arrived(&self, session: SessionId) -> Result<(), StoreError> {
        self.changes_unsent(session, |unsent| unsent.going = None)
            .map(drop)
    }

    pub fn message_turns_back(&self, session: SessionId) -> Result<(), StoreError> {
        self.changes_unsent(session, Unsent::turns_back).map(drop)
    }

    pub fn messages_turn_back(&self) -> Result<(), StoreError> {
        let on_their_way = self.unsent()?.into_iter();
        for (session, _) in on_their_way.filter(|(_, unsent)| unsent.going.is_some()) {
            self.message_turns_back(session)?;
        }
        Ok(())
    }

    pub fn messages_wait_for_the_person(&self, session: SessionId) -> Result<(), StoreError> {
        let held = self.changes_unsent(session, |unsent| {
            unsent.going = None;
            unsent.is_held = !unsent.queued.is_empty();
        });
        held.map(drop)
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
