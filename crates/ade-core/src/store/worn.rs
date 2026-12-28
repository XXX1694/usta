use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::StoreError;
use crate::ids::SessionId;
use crate::session::TaskSession;
use crate::worn::Worn;

const TABLE: &str = "CREATE TABLE IF NOT EXISTS session_signs (
    id TEXT PRIMARY KEY NOT NULL, ink INTEGER NOT NULL, dots INTEGER NOT NULL)";

fn is_kept(connection: &Connection) -> Result<bool, StoreError> {
    let found = connection
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'session_signs'",
            [],
            |_| Ok(()),
        )
        .optional()?;
    Ok(found.is_some())
}

pub(super) fn keep(connection: &Connection, session: &TaskSession) -> Result<(), StoreError> {
    let Some(worn) = session.sign else {
        return Ok(());
    };
    connection.execute_batch(TABLE)?;
    connection.execute(
        "INSERT OR IGNORE INTO session_signs (id, ink, dots) VALUES (?1, ?2, ?3)",
        params![session.id.to_string(), worn.ink, worn.dots],
    )?;
    Ok(())
}

pub(super) fn forget(connection: &Connection, id: SessionId) -> Result<(), StoreError> {
    if is_kept(connection)? {
        let id = id.to_string();
        connection.execute("DELETE FROM session_signs WHERE id = ?1", params![id])?;
    }
    Ok(())
}

pub(super) fn wear(
    connection: &Connection,
    sessions: &mut [TaskSession],
) -> Result<(), StoreError> {
    if sessions.is_empty() || !is_kept(connection)? {
        return Ok(());
    }
    let mut statement = connection.prepare("SELECT id, ink, dots FROM session_signs")?;
    let kept = statement.query_map([], |row| {
        let worn = Worn {
            ink: row.get(1)?,
            dots: row.get(2)?,
        };
        Ok((row.get::<_, String>(0)?, worn))
    })?;
    let kept: HashMap<String, Worn> = kept.collect::<rusqlite::Result<_>>()?;
    for session in sessions {
        session.sign = kept.get(&session.id.to_string()).copied();
    }
    Ok(())
}
