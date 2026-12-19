use rusqlite::Connection;

use crate::error::StoreError;

const MIGRATIONS: &[&str] = &["CREATE TABLE sessions (
        id TEXT PRIMARY KEY NOT NULL,
        title TEXT NOT NULL,
        prompt TEXT NOT NULL,
        project_root TEXT NOT NULL,
        branch TEXT,
        slot INTEGER,
        stage TEXT NOT NULL,
        agent_status TEXT NOT NULL,
        gate_status TEXT NOT NULL,
        permission_mode TEXT NOT NULL,
        diff_added INTEGER NOT NULL,
        diff_removed INTEGER NOT NULL,
        diff_files INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );
    CREATE TABLE trace_events (
        id TEXT PRIMARY KEY NOT NULL,
        session_id TEXT NOT NULL,
        parent_id TEXT,
        stage TEXT NOT NULL,
        agent TEXT NOT NULL,
        kind TEXT NOT NULL,
        summary TEXT NOT NULL,
        payload TEXT NOT NULL,
        started_at INTEGER NOT NULL,
        finished_at INTEGER
    );
    CREATE INDEX trace_events_by_session ON trace_events (session_id, started_at, id);
    CREATE TABLE handoff_packets (
        id TEXT PRIMARY KEY NOT NULL,
        session_id TEXT NOT NULL,
        from_stage TEXT NOT NULL,
        to_stage TEXT NOT NULL,
        attempt INTEGER NOT NULL,
        body TEXT NOT NULL,
        created_at INTEGER NOT NULL
    );
    CREATE INDEX handoff_packets_by_session ON handoff_packets (session_id, created_at, id);"];

pub(super) fn supported_version() -> u32 {
    u32::try_from(MIGRATIONS.len()).unwrap_or(u32::MAX)
}

pub(super) fn current_version(connection: &Connection) -> Result<u32, StoreError> {
    Ok(connection.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

pub(super) fn migrate(connection: &mut Connection) -> Result<(), StoreError> {
    let found = current_version(connection)?;
    let supported = supported_version();
    if found > supported {
        return Err(StoreError::SchemaTooNew { found, supported });
    }
    let applied = usize::try_from(found).unwrap_or(usize::MAX);
    for (ix, sql) in MIGRATIONS.iter().enumerate().skip(applied) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(sql)?;
        let version = u32::try_from(ix + 1).unwrap_or(u32::MAX);
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(())
}
