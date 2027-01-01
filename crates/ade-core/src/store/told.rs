use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use super::codec::{count, encode_tag, millis, parse_id, timestamp};
use crate::error::StoreError;
use crate::forge::IssueLink;
use crate::ids::SessionId;

const TABLE: &str = "CREATE TABLE IF NOT EXISTS issue_told (
    session_id TEXT PRIMARY KEY NOT NULL, told_at INTEGER NOT NULL)";
const OF_ANOTHER_ISSUE: &str = "DELETE FROM issue_told WHERE session_id = ?1 AND NOT EXISTS (
    SELECT 1 FROM issue_links WHERE session_id = ?1
    AND kind = ?2 AND domain = ?3 AND path = ?4 AND number = ?5)";
const KEEP: &str = "INSERT INTO issue_told (session_id, told_at)
    SELECT ?1, ?2 WHERE EXISTS (SELECT 1 FROM issue_links WHERE session_id = ?1)
    ON CONFLICT (session_id) DO UPDATE SET told_at = MAX(told_at, excluded.told_at)";

fn is_kept(connection: &Connection) -> Result<bool, StoreError> {
    let found = connection
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'issue_told'",
            [],
            |_| Ok(()),
        )
        .optional()?;
    Ok(found.is_some())
}

pub(super) fn forget_what_another_issue_was_told(
    connection: &Connection,
    session: &str,
    link: &IssueLink,
) -> Result<(), StoreError> {
    if is_kept(connection)? {
        let repo = &link.id.repo;
        let kind = encode_tag(&repo.kind)?;
        let number = count(link.id.number);
        connection.execute(
            OF_ANOTHER_ISSUE,
            params![session, kind, repo.domain, repo.path, number],
        )?;
    }
    Ok(())
}

pub(super) fn keep(
    connection: &Connection,
    session: &str,
    link: &IssueLink,
) -> Result<(), StoreError> {
    let Some(told_at) = link.told_at else {
        return Ok(());
    };
    connection.execute_batch(TABLE)?;
    connection.execute(KEEP, params![session, millis(told_at)])?;
    Ok(())
}

pub(super) fn forget(connection: &Connection, session: &str) -> Result<(), StoreError> {
    if is_kept(connection)? {
        connection.execute(
            "DELETE FROM issue_told WHERE session_id = ?1",
            params![session],
        )?;
    }
    Ok(())
}

pub(super) fn forget_project(connection: &Connection, project: &str) -> Result<(), StoreError> {
    if is_kept(connection)? {
        connection.execute(
            "DELETE FROM issue_told WHERE session_id IN \
             (SELECT id FROM sessions WHERE project_id = ?1)",
            params![project],
        )?;
    }
    Ok(())
}

pub(super) fn join(
    connection: &Connection,
    links: &mut HashMap<SessionId, IssueLink>,
) -> Result<(), StoreError> {
    if links.is_empty() || !is_kept(connection)? {
        return Ok(());
    }
    let mut statement = connection.prepare("SELECT session_id, told_at FROM issue_told")?;
    let kept = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    for told in kept {
        let (session, at) = told?;
        let session: SessionId = parse_id("issue_told.session_id", &session)?;
        if let Some(link) = links.get_mut(&session) {
            link.told_at = Some(timestamp("issue_told.told_at", at)?);
        }
    }
    Ok(())
}
