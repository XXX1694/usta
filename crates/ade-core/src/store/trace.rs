use rusqlite::params;

use super::Store;
use super::details::row::{self, THAT_RUN_GIT};
use crate::error::StoreError;
use crate::ids::{ActivityId, ProjectId, SessionId};
use crate::made::GitCommand;
use crate::trace::TraceEvent;

impl Store {
    pub fn upsert_trace_event(&self, event: &TraceEvent) -> Result<(), StoreError> {
        row::upsert(&*self.lock()?, event)
    }

    pub fn trace_events(&self, session_id: SessionId) -> Result<Vec<TraceEvent>, StoreError> {
        row::events(
            &*self.lock()?,
            "WHERE session_id = ?1 ORDER BY started_at, id",
            [session_id.to_string()],
        )
    }

    pub fn git_commands(&self, project: ProjectId) -> Result<Vec<GitCommand>, StoreError> {
        let told = row::events(
            &*self.lock()?,
            &format!(
                "{THAT_RUN_GIT} \
                 AND session_id IN (SELECT id FROM sessions WHERE project_id = ?1) \
                 ORDER BY started_at, id"
            ),
            [project.to_string()],
        )?;
        Ok(told.iter().filter_map(GitCommand::of).collect())
    }

    pub fn activity_trace_events(
        &self,
        activity_id: ActivityId,
    ) -> Result<Vec<TraceEvent>, StoreError> {
        row::events(
            &*self.lock()?,
            "WHERE activity_id = ?1 ORDER BY started_at, id",
            [activity_id.to_string()],
        )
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
