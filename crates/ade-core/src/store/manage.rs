use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};

use super::codec::{bounded, decode_tag, millis, optional_id, parse_id};
use super::{Store, session, worn};
use crate::error::StoreError;
use crate::ids::{ProjectId, SessionId};
use crate::session::{AgentKind, TaskSession};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EarlierCount {
    pub project: ProjectId,
    pub archived: bool,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EarlierTitle {
    pub id: SessionId,
    pub project: Option<ProjectId>,
    pub agent: AgentKind,
    pub title: String,
    pub updated_at: DateTime<Utc>,
}

pub(super) const HISTORY: [&str; 10] = [
    "trace_events",
    "heard_events",
    "activity_items",
    "handoff_packets",
    "unsent",
    "session_commits",
    "forge_prs",
    "forge_watch",
    "forge_repairs",
    "issue_links",
];
const NOT_HELD: &str = "id NOT IN (SELECT value FROM json_each(?1))";

pub(super) fn delete(connection: &Connection, id: SessionId) -> Result<(), StoreError> {
    let id = id.to_string();
    for table in HISTORY {
        connection.execute(
            &format!("DELETE FROM {table} WHERE session_id = ?1"),
            params![id],
        )?;
    }
    super::told::forget(connection, &id)?;
    super::queue::forget_session(connection, &id)?;
    connection.execute("DELETE FROM sessions WHERE id = ?1", params![id])?;
    connection.execute(
        "INSERT OR IGNORE INTO deleted_sessions (id) VALUES (?1)",
        params![id],
    )?;
    Ok(())
}

fn listed(held: &[SessionId]) -> Result<String, StoreError> {
    let ids: Vec<String> = held.iter().map(SessionId::to_string).collect();
    Ok(serde_json::to_string(&ids)?)
}

fn mark(connection: &Connection, session: &TaskSession) -> Result<usize, StoreError> {
    Ok(connection.execute(
        "UPDATE sessions SET given_title = ?2, archived = ?3, seen_at = ?4 WHERE id = ?1",
        params![
            session.id.to_string(),
            session.given_title,
            session.archived,
            session.seen_at.map(millis),
        ],
    )?)
}

impl Store {
    pub fn delete_session(&self, id: SessionId) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        delete(&transaction, id)?;
        worn::forget(&transaction, id)?;
        transaction.commit()?;
        self.has_forgotten(&connection);
        Ok(())
    }

    pub fn keep_marks(&self, session: &TaskSession) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        if mark(&transaction, session)? == 0 {
            session::upsert(&transaction, session)?;
            mark(&transaction, session)?;
        }
        worn::keep(&transaction, session)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn recent_sessions(&self, limit: usize) -> Result<Vec<TaskSession>, StoreError> {
        self.query_sessions("WHERE archived = 0 LIMIT ?1", params![bounded(limit)])
    }

    pub fn earlier_counts(&self, held: &[SessionId]) -> Result<Vec<EarlierCount>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(&format!(
            "SELECT project_id, archived, COUNT(*) FROM sessions \
             WHERE project_id IS NOT NULL AND {NOT_HELD} GROUP BY project_id, archived"
        ))?;
        let rows = statement
            .query_map(params![listed(held)?], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, bool>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter()
            .map(|(project, archived, count)| {
                Ok(EarlierCount {
                    project: parse_id("sessions.project_id", &project)?,
                    archived,
                    count: usize::try_from(count).unwrap_or(0),
                })
            })
            .collect()
    }

    pub fn earlier_sessions(
        &self,
        project: ProjectId,
        archived: bool,
        held: &[SessionId],
        limit: usize,
    ) -> Result<Vec<TaskSession>, StoreError> {
        self.query_sessions(
            &format!("WHERE {NOT_HELD} AND project_id = ?2 AND archived = ?3 LIMIT ?4"),
            params![listed(held)?, project.to_string(), archived, bounded(limit)],
        )
    }

    pub fn earlier_titles(
        &self,
        held: &[SessionId],
        limit: usize,
    ) -> Result<Vec<EarlierTitle>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(&format!(
            "SELECT id, project_id, agent, COALESCE(given_title, title), updated_at FROM sessions \
             WHERE archived = 0 AND {NOT_HELD} ORDER BY updated_at DESC, id DESC LIMIT ?2"
        ))?;
        let rows = statement
            .query_map(params![listed(held)?, bounded(limit)], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter()
            .map(|(id, project, agent, title, updated)| {
                Ok(EarlierTitle {
                    id: parse_id("sessions.id", &id)?,
                    project: optional_id("sessions.project_id", project.as_deref())?,
                    agent: decode_tag(agent)?,
                    title,
                    updated_at: DateTime::from_timestamp_millis(updated).unwrap_or_default(),
                })
            })
            .collect()
    }
}
