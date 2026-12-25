use rusqlite::{Connection, Row, params};

use crate::error::StoreError;
use crate::ids::RoutineId;
use crate::queue::{Routine, RoutineDraft};
use crate::store::codec::{millis, parse_id, timestamp};

const UPSERT: &str = "INSERT INTO queue_routines (id, project_id, draft, is_on, since, created_at) \
    VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT (id) DO UPDATE SET \
    project_id = excluded.project_id, draft = excluded.draft, is_on = excluded.is_on, \
    since = excluded.since";

pub(super) fn upsert(connection: &Connection, routine: &Routine) -> Result<(), StoreError> {
    connection.execute(
        UPSERT,
        params![
            routine.id.to_string(),
            routine.project().to_string(),
            serde_json::to_string(&routine.draft)?,
            routine.is_on,
            millis(routine.since),
            millis(routine.created_at),
        ],
    )?;
    Ok(())
}

fn read(row: &Row<'_>) -> Result<Routine, StoreError> {
    let (id, draft): (String, String) = (row.get("id")?, row.get("draft")?);
    let draft: RoutineDraft = serde_json::from_str(&draft)?;
    Ok(Routine {
        id: parse_id("queue_routines.id", &id)?,
        draft,
        is_on: row.get("is_on")?,
        since: timestamp("since", row.get("since")?)?,
        created_at: timestamp("created_at", row.get("created_at")?)?,
    })
}

pub(super) fn all(connection: &Connection) -> Result<Vec<Routine>, StoreError> {
    let sql = "SELECT id, draft, is_on, since, created_at FROM queue_routines \
        ORDER BY created_at, id";
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query([])?;
    let mut routines = Vec::new();
    while let Some(row) = rows.next()? {
        routines.push(read(row)?);
    }
    Ok(routines)
}

pub(super) fn remove(connection: &Connection, id: RoutineId) -> Result<(), StoreError> {
    connection.execute(
        "DELETE FROM queue_routines WHERE id = ?1",
        params![id.to_string()],
    )?;
    Ok(())
}
