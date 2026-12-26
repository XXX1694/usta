use ade_words::{self as say, Tongue, said_in};
use rusqlite::{Connection, params};

use super::Store;
use super::codec::{bounded, parse_id, timestamp};
use super::details::row::{self, THAT_RUN_GIT};
use crate::error::StoreError;
use crate::ids::SessionId;
use crate::line_of_work::{Happening, LineOfWork, MOST_REQUESTS, edited};

const REQUESTS: &str = "WHERE session_id = ?1 AND parent_id IS NULL \
     AND kind IN ('prompt', 'subagent', 'letter', 'device_action') AND kind = 'prompt' \
     ORDER BY started_at DESC, id DESC LIMIT ?2";
const CHECKS: &str = "WHERE session_id = ?1 AND started_at >= ?2 \
     AND kind IN ('file_edit', 'gate_check') AND kind = 'gate_check'";
const RETURNS: &str = "WHERE session_id = ?1 AND started_at >= ?2 \
     AND kind = 'tool_call' AND summary IN (?3, ?4, ?5)";
const EDITS: &str = "SELECT id, started_at, finished_at, summary FROM trace_events \
     WHERE session_id = ?1 AND started_at >= ?2 \
     AND kind IN ('file_edit', 'gate_check') AND kind = 'file_edit'";

fn edits(connection: &Connection, session: &str, since: i64) -> Result<Vec<Happening>, StoreError> {
    let mut asked = connection.prepare_cached(EDITS)?;
    let mut rows = asked.query(params![session, since])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let (at, until): (i64, Option<i64>) = (row.get(1)?, row.get(2)?);
        found.push(Happening {
            id: parse_id("trace_events.id", &row.get::<_, String>(0)?)?,
            at: timestamp("trace_events.started_at", at)?,
            until: timestamp("trace_events.finished_at", until.unwrap_or(at))?,
            what: edited(&row.get::<_, String>(3)?),
        });
    }
    Ok(found)
}

impl Store {
    pub fn line_of(&self, id: SessionId) -> Result<LineOfWork, StoreError> {
        let connection = self.lock()?;
        let session = id.to_string();
        let mut line = LineOfWork::default();
        let asked = params![session, bounded(MOST_REQUESTS)];
        for event in row::events(&connection, REQUESTS, asked)?.iter().rev() {
            line.hears(event);
        }
        let Some(first) = line.requests().first() else {
            return Ok(line);
        };
        let since = first.at.timestamp_millis();
        let [english, russian, kazakh] = [Tongue::English, Tongue::Russian, Tongue::Kazakh]
            .map(|tongue| said_in(tongue, say::back::returned));
        let git = format!("{THAT_RUN_GIT} AND session_id = ?1 AND started_at >= ?2");
        let mut events = row::events(&connection, CHECKS, params![session, since])?;
        events.extend(row::events(&connection, &git, params![session, since])?);
        events.extend(row::events(
            &connection,
            RETURNS,
            params![session, since, english, russian, kazakh],
        )?);
        for event in &events {
            line.hears(event);
        }
        for edit in edits(&connection, &session, since)? {
            line.learns(id, edit);
        }
        line.begins_to_count();
        Ok(line)
    }

    pub fn commits_of(&self, session: SessionId) -> Result<Vec<String>, StoreError> {
        let connection = self.lock()?;
        let mut asked =
            connection.prepare_cached("SELECT hash FROM session_commits WHERE session_id = ?1")?;
        let found = asked.query_map([session.to_string()], |row| row.get(0))?;
        Ok(found.collect::<rusqlite::Result<Vec<String>>>()?)
    }
}
