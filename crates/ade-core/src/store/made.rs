use rusqlite::params;

use super::Store;
use super::codec::parse_id;
use crate::error::StoreError;
use crate::ids::{ProjectId, SessionId};

impl Store {
    pub fn keep_commit(&self, session: SessionId, hash: &str) -> Result<(), StoreError> {
        self.lock()?.execute(
            "INSERT INTO session_commits (hash, session_id) VALUES (?1, ?2) \
             ON CONFLICT (hash) DO UPDATE SET session_id = excluded.session_id",
            params![hash, session.to_string()],
        )?;
        Ok(())
    }

    pub fn commits_made(&self, project: ProjectId) -> Result<Vec<(String, SessionId)>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT made.hash, made.session_id FROM session_commits AS made \
             JOIN sessions ON sessions.id = made.session_id WHERE sessions.project_id = ?1",
        )?;
        let rows = statement
            .query_map(params![project.to_string()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter()
            .map(|(hash, id)| Ok((hash, parse_id("session_commits.session_id", &id)?)))
            .collect()
    }
}
