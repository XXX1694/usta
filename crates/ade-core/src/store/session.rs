use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, Row, params};

use super::Store;
use super::codec::{decode_tag, encode_tag, millis, parse_id, timestamp};
use crate::error::StoreError;
use crate::ids::SessionId;
use crate::session::{DiffStat, TaskSession};

const COLUMNS: &str = "id, title, prompt, project_root, branch, slot, stage, agent_status, \
     gate_status, permission_mode, diff_added, diff_removed, diff_files, created_at, updated_at";

struct SessionRow {
    id: String,
    title: String,
    prompt: String,
    project_root: String,
    branch: Option<String>,
    slot: Option<u8>,
    stage: String,
    agent_status: String,
    gate_status: String,
    permission_mode: String,
    diff: DiffStat,
    created_at: i64,
    updated_at: i64,
}

impl SessionRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?,
            prompt: row.get(2)?,
            project_root: row.get(3)?,
            branch: row.get(4)?,
            slot: row.get(5)?,
            stage: row.get(6)?,
            agent_status: row.get(7)?,
            gate_status: row.get(8)?,
            permission_mode: row.get(9)?,
            diff: DiffStat {
                added: row.get(10)?,
                removed: row.get(11)?,
                files: row.get(12)?,
            },
            created_at: row.get(13)?,
            updated_at: row.get(14)?,
        })
    }

    fn decode(self) -> Result<TaskSession, StoreError> {
        let mut session =
            TaskSession::new(self.title, self.prompt, PathBuf::from(self.project_root))
                .with_id(parse_id("sessions.id", &self.id)?)
                .with_stage(decode_tag(self.stage)?)
                .with_agent_status(decode_tag(self.agent_status)?)
                .with_gate_status(decode_tag(self.gate_status)?)
                .with_permission_mode(decode_tag(self.permission_mode)?)
                .with_diff(self.diff)
                .with_timestamps(
                    timestamp("sessions.created_at", self.created_at)?,
                    timestamp("sessions.updated_at", self.updated_at)?,
                );
        session.branch = self.branch;
        session.slot = self.slot;
        Ok(session)
    }
}

pub(super) fn upsert(connection: &Connection, session: &TaskSession) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO sessions (id, title, prompt, project_root, branch, slot, stage, agent_status, \
         gate_status, permission_mode, diff_added, diff_removed, diff_files, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15) \
         ON CONFLICT (id) DO UPDATE SET title = excluded.title, prompt = excluded.prompt, \
         project_root = excluded.project_root, branch = excluded.branch, slot = excluded.slot, \
         stage = excluded.stage, agent_status = excluded.agent_status, \
         gate_status = excluded.gate_status, permission_mode = excluded.permission_mode, \
         diff_added = excluded.diff_added, diff_removed = excluded.diff_removed, \
         diff_files = excluded.diff_files, updated_at = excluded.updated_at",
        params![
            session.id.to_string(),
            session.title,
            session.prompt,
            session.project_root.to_string_lossy(),
            session.branch,
            session.slot,
            encode_tag(&session.stage)?,
            encode_tag(&session.agent_status)?,
            encode_tag(&session.gate_status)?,
            encode_tag(&session.permission_mode)?,
            session.diff.added,
            session.diff.removed,
            session.diff.files,
            millis(session.created_at),
            millis(session.updated_at),
        ],
    )?;
    Ok(())
}

impl Store {
    pub fn upsert_session(&self, session: &TaskSession) -> Result<(), StoreError> {
        upsert(&*self.lock()?, session)
    }

    pub fn session(&self, id: SessionId) -> Result<Option<TaskSession>, StoreError> {
        let connection = self.lock()?;
        let row = connection
            .query_row(
                &format!("SELECT {COLUMNS} FROM sessions WHERE id = ?1"),
                params![id.to_string()],
                SessionRow::read,
            )
            .optional()?;
        row.map(SessionRow::decode).transpose()
    }

    pub fn sessions(&self) -> Result<Vec<TaskSession>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS} FROM sessions ORDER BY updated_at DESC, id DESC"
        ))?;
        let rows = statement
            .query_map([], SessionRow::read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(SessionRow::decode).collect()
    }
}
