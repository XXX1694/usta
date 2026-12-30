use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::StoreError;
use crate::queue::{QueuedTask, TaskIssue};

const TABLE: &str = "CREATE TABLE IF NOT EXISTS queue_issues (
    task_id TEXT PRIMARY KEY NOT NULL, issue TEXT NOT NULL)";

fn are_kept(connection: &Connection) -> Result<bool, StoreError> {
    let found = connection
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'queue_issues'",
            [],
            |_| Ok(()),
        )
        .optional()?;
    Ok(found.is_some())
}

pub(super) fn keep(connection: &Connection, task: &QueuedTask) -> Result<(), StoreError> {
    let id = task.id.to_string();
    let Some(issue) = &task.issue else {
        if are_kept(connection)? {
            connection.execute("DELETE FROM queue_issues WHERE task_id = ?1", params![id])?;
        }
        return Ok(());
    };
    connection.execute_batch(TABLE)?;
    connection.execute(
        "INSERT INTO queue_issues (task_id, issue) VALUES (?1, ?2) \
         ON CONFLICT (task_id) DO UPDATE SET issue = excluded.issue",
        params![id, serde_json::to_string(issue)?],
    )?;
    Ok(())
}

pub(super) fn forget_those_of_nobody(connection: &Connection) -> Result<(), StoreError> {
    if are_kept(connection)? {
        connection.execute(
            "DELETE FROM queue_issues WHERE task_id NOT IN (SELECT id FROM queue_tasks)",
            [],
        )?;
    }
    Ok(())
}

pub(super) fn join(connection: &Connection, tasks: &mut [QueuedTask]) -> Result<(), StoreError> {
    if tasks.is_empty() || !are_kept(connection)? {
        return Ok(());
    }
    let mut statement = connection.prepare("SELECT task_id, issue FROM queue_issues")?;
    let kept = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut kept: HashMap<String, String> = kept.collect::<rusqlite::Result<_>>()?;
    for task in tasks {
        let told = kept.remove(&task.id.to_string());
        let issue = told.map(|told| serde_json::from_str::<TaskIssue>(&told));
        task.issue = issue.transpose()?.map(Box::new);
    }
    Ok(())
}
