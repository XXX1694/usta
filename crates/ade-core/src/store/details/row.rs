use rusqlite::{Connection, Error, Params, Row, params};

use super::Details;
use crate::error::StoreError;
use crate::store::codec::{
    decode_fact, decode_tag, encode_fact, encode_tag, millis, optional_id, parse_id, timestamp,
};
use crate::store::spoken::hear;
use crate::trace::TraceEvent;

pub(in crate::store) const THAT_RUN_GIT: &str = "INDEXED BY trace_events_git \
     WHERE kind = 'command' AND (runs_git = 1 OR instr(payload, 'git ') > 0)";

const COLUMNS: &str = "id, session_id, parent_id, stage, agent, kind, summary, payload, started_at, \
     finished_at, activity_id, level, fact";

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
    activity_id: Option<String>,
    level: String,
    fact: Option<String>,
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
            payload: row.get::<_, Details>(7)?.0,
            started_at: row.get(8)?,
            finished_at: row.get(9)?,
            activity_id: row.get(10)?,
            level: row.get(11)?,
            fact: row.get(12)?,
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
        .with_level(decode_tag(self.level)?)
        .with_payload(serde_json::from_str(&self.payload)?)
        .with_timestamps(
            timestamp("trace_events.started_at", self.started_at)?,
            finished_at,
        );
        event.fact = decode_fact(self.fact.as_deref());
        event.parent_id = optional_id("trace_events.parent_id", self.parent_id.as_deref())?;
        event.activity_id = optional_id("trace_events.activity_id", self.activity_id.as_deref())?;
        Ok(event)
    }
}

fn asking(rest: &str) -> String {
    format!("SELECT {COLUMNS} FROM trace_events {rest}")
}

pub(in crate::store) fn events(
    connection: &Connection,
    rest: &str,
    with: impl Params,
) -> Result<Vec<TraceEvent>, StoreError> {
    let mut asked = connection.prepare_cached(&asking(rest))?;
    let rows = asked
        .query_map(with, TraceRow::read)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter().map(TraceRow::decode).collect()
}

pub(in crate::store) fn legible_events(
    connection: &Connection,
    rest: &str,
    wanted: impl Fn(&TraceEvent) -> bool,
) -> Result<Vec<TraceEvent>, StoreError> {
    let mut asked = connection.prepare(&asking(rest))?;
    let mut found = Vec::new();
    for row in asked.query_map([], TraceRow::read)? {
        let event = match row {
            Err(Error::FromSqlConversionFailure(..)) => continue,
            row => row?.decode(),
        };
        found.extend(event.ok().filter(&wanted));
    }
    Ok(found)
}

pub(in crate::store) struct Legible {
    pub(in crate::store) events: Vec<TraceEvent>,
    pub(in crate::store) rows: usize,
    pub(in crate::store) last: Option<(i64, String)>,
}

pub(in crate::store) fn legible(
    connection: &Connection,
    rest: &str,
    with: impl Params,
) -> Result<Legible, StoreError> {
    let places = format!("SELECT started_at, id FROM trace_events {rest}");
    let places = connection
        .prepare_cached(&places)?
        .query_map(with, |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(i64, String)>>>()?;
    let mut asked = connection.prepare_cached(&asking("WHERE id = ?1"))?;
    let mut events = Vec::with_capacity(places.len());
    for (_, id) in &places {
        let row = match asked.query_row([id], TraceRow::read) {
            Err(Error::FromSqlConversionFailure(..)) => continue,
            row => row?,
        };
        events.extend(row.decode().ok());
    }
    Ok(Legible {
        events,
        rows: places.len(),
        last: places.into_iter().next_back(),
    })
}

pub(in crate::store) fn keep_settled(
    connection: &Connection,
    event: &TraceEvent,
) -> Result<(), StoreError> {
    connection.execute(
        "UPDATE trace_events SET payload = ?2, finished_at = ?3 WHERE id = ?1",
        params![
            event.id.to_string(),
            serde_json::to_string(&event.payload)?,
            event.finished_at.map(millis),
        ],
    )?;
    Ok(())
}

pub(in crate::store) fn upsert(
    connection: &Connection,
    event: &TraceEvent,
) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO trace_events (id, session_id, parent_id, stage, agent, kind, summary, \
         payload, started_at, finished_at, activity_id, level, fact) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13) \
         ON CONFLICT (id) DO UPDATE SET parent_id = excluded.parent_id, stage = excluded.stage, \
         agent = excluded.agent, kind = excluded.kind, summary = excluded.summary, \
         payload = excluded.payload, started_at = CASE excluded.kind WHEN 'drawing' THEN \
         min(trace_events.started_at, excluded.started_at) ELSE excluded.started_at END, \
         finished_at = excluded.finished_at, activity_id = excluded.activity_id, \
         level = excluded.level, fact = excluded.fact",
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
            event.activity_id.map(|id| id.to_string()),
            encode_tag(&event.level)?,
            encode_fact(event.fact.as_ref())?,
        ],
    )?;
    hear(connection, event)
}
