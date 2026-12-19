use rusqlite::{Connection, Row, params};

use super::Store;
use super::codec::{decode_tag, encode_tag, millis, parse_id, timestamp};
use crate::error::StoreError;
use crate::ids::SessionId;
use crate::trace::TraceEvent;

struct TraceRow {
    id: String,
    session_id: String,
    parent_id: Option<String>,
    stage: String,
    agent: String,
    kind: String,
    summary: String,
    payload: String,
    started_at: i64,
    finished_at: Option<i64>,
}

impl TraceRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            session_id: row.get(1)?,
            parent_id: row.get(2)?,
            stage: row.get(3)?,
            agent: row.get(4)?,
            kind: row.get(5)?,
            summary: row.get(6)?,
            payload: row.get(7)?,
            started_at: row.get(8)?,
            finished_at: row.get(9)?,
        })
    }

    fn decode(self) -> Result<TraceEvent, StoreError> {
        let finished_at = self
            .finished_at
            .map(|millis| timestamp("trace_events.finished_at", millis))
            .transpose()?;
        let mut event = TraceEvent::new(
            parse_id("trace_events.session_id", &self.session_id)?,
            decode_tag(self.stage)?,
            self.agent,
            decode_tag(self.kind)?,
            self.summary,
        )
        .with_id(parse_id("trace_events.id", &self.id)?)
        .with_payload(serde_json::from_str(&self.payload)?)
        .with_timestamps(
            timestamp("trace_events.started_at", self.started_at)?,
            finished_at,
        );
        event.parent_id = self
            .parent_id
            .as_deref()
            .map(|text| parse_id("trace_events.parent_id", text))
            .transpose()?;
        Ok(event)
    }
}

pub(super) fn upsert(connection: &Connection, event: &TraceEvent) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO trace_events (id, session_id, parent_id, stage, agent, kind, summary, \
         payload, started_at, finished_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10) \
         ON CONFLICT (id) DO UPDATE SET parent_id = excluded.parent_id, stage = excluded.stage, \
         agent = excluded.agent, kind = excluded.kind, summary = excluded.summary, \
         payload = excluded.payload, started_at = excluded.started_at, \
         finished_at = excluded.finished_at",
        params![
            event.id.to_string(),
            event.session_id.to_string(),
            event.parent_id.map(|id| id.to_string()),
            encode_tag(&event.stage)?,
            event.agent,
            encode_tag(&event.kind)?,
            event.summary,
            serde_json::to_string(&event.payload)?,
            millis(event.started_at),
            event.finished_at.map(millis),
        ],
    )?;
    Ok(())
}

impl Store {
    pub fn upsert_trace_event(&self, event: &TraceEvent) -> Result<(), StoreError> {
        upsert(&*self.lock()?, event)
    }

    pub fn trace_events(&self, session_id: SessionId) -> Result<Vec<TraceEvent>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT id, session_id, parent_id, stage, agent, kind, summary, payload, started_at, \
             finished_at FROM trace_events WHERE session_id = ?1 ORDER BY started_at, id",
        )?;
        let rows = statement
            .query_map(params![session_id.to_string()], TraceRow::read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(TraceRow::decode).collect()
    }

    pub fn trace_event_count(&self, session_id: SessionId) -> Result<u64, StoreError> {
        let connection = self.lock()?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM trace_events WHERE session_id = ?1",
            params![session_id.to_string()],
            |row| row.get(0),
        )?;
        Ok(u64::try_from(count).unwrap_or(0))
    }
}
