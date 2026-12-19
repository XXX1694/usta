use rusqlite::{Connection, Row, params};

use super::Store;
use super::codec::{decode_tag, encode_tag, millis, parse_id, timestamp};
use crate::activity::ActivityItem;
use crate::error::StoreError;
use crate::ids::SessionId;

struct ActivityRow {
    id: String,
    session_id: String,
    role: String,
    text: String,
    state: String,
    started_at: i64,
    finished_at: Option<i64>,
}

impl ActivityRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            session_id: row.get(1)?,
            role: row.get(2)?,
            text: row.get(3)?,
            state: row.get(4)?,
            started_at: row.get(5)?,
            finished_at: row.get(6)?,
        })
    }

    fn decode(self) -> Result<ActivityItem, StoreError> {
        let finished_at = self
            .finished_at
            .map(|millis| timestamp("activity_items.finished_at", millis))
            .transpose()?;
        let mut item = ActivityItem::new(
            parse_id("activity_items.session_id", &self.session_id)?,
            self.role,
            self.text,
        )
        .with_id(parse_id("activity_items.id", &self.id)?);
        item.state = decode_tag(self.state)?;
        Ok(item.with_timestamps(
            timestamp("activity_items.started_at", self.started_at)?,
            finished_at,
        ))
    }
}

pub(super) fn upsert(connection: &Connection, item: &ActivityItem) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO activity_items (id, session_id, role, text, state, started_at, finished_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
         ON CONFLICT (id) DO UPDATE SET role = excluded.role, text = excluded.text, \
         state = excluded.state, started_at = excluded.started_at, \
         finished_at = excluded.finished_at",
        params![
            item.id.to_string(),
            item.session_id.to_string(),
            item.role,
            item.text,
            encode_tag(&item.state)?,
            millis(item.started_at),
            item.finished_at.map(millis),
        ],
    )?;
    Ok(())
}

impl Store {
    pub fn upsert_activity(&self, item: &ActivityItem) -> Result<(), StoreError> {
        upsert(&*self.lock()?, item)
    }

    pub fn activities(&self, session_id: SessionId) -> Result<Vec<ActivityItem>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT id, session_id, role, text, state, started_at, finished_at \
             FROM activity_items WHERE session_id = ?1 ORDER BY started_at, id",
        )?;
        let rows = statement
            .query_map(params![session_id.to_string()], ActivityRow::read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(ActivityRow::decode).collect()
    }
}
