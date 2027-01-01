use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};

use super::Store;
use super::codec::{millis, parse_id, timestamp};
use super::manage::HISTORY;
use crate::error::StoreError;
use crate::ids::{ProjectId, SessionId};
use crate::project::{Project, Surface, written_one_way};

const COLUMNS: &str =
    "id, name, root, stack, surfaces, max_slots, created_at, updated_at, position";
const OWNED_SESSIONS: &str = "SELECT id FROM sessions WHERE project_id = ?1";

struct ProjectRow {
    id: String,
    name: String,
    root: String,
    stack: Option<String>,
    surfaces: String,
    max_slots: u8,
    created_at: i64,
    updated_at: i64,
    position: u32,
}

impl ProjectRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            root: row.get(2)?,
            stack: row.get(3)?,
            surfaces: row.get(4)?,
            max_slots: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
            position: row.get(8)?,
        })
    }

    fn decode(self) -> Result<Project, StoreError> {
        let surfaces: Vec<Surface> = serde_json::from_str(&self.surfaces)?;
        let mut project = Project::new(self.name, PathBuf::from(self.root))
            .with_id(parse_id("projects.id", &self.id)?)
            .with_surfaces(surfaces)
            .with_max_slots(self.max_slots)
            .with_position(self.position)
            .with_timestamps(
                timestamp("projects.created_at", self.created_at)?,
                timestamp("projects.updated_at", self.updated_at)?,
            );
        project.stack = self.stack;
        Ok(project)
    }
}

fn owner_of_root(connection: &Connection, project: &Project) -> Result<Option<String>, StoreError> {
    let mut others = connection.prepare("SELECT id, root FROM projects WHERE id != ?1")?;
    let rows = others.query_map(params![project.id.to_string()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (owner, root) = row?;
        if Path::new(&root) == project.root {
            return Ok(Some(owner));
        }
    }
    Ok(None)
}

fn own_root(connection: &Connection, project: &Project) -> Result<Option<String>, StoreError> {
    let mut own = connection.prepare("SELECT root FROM projects WHERE id = ?1")?;
    let root = own.query_row(params![project.id.to_string()], |row| {
        row.get::<_, String>(0)
    });
    let kept = root.optional()?;
    Ok(kept.filter(|root| Path::new(root) == project.root))
}

pub(super) fn upsert(connection: &Connection, project: &Project) -> Result<(), StoreError> {
    let folder = written_one_way(&project.root);
    let mut root = folder.to_string_lossy();
    if let Some(owner) = owner_of_root(connection, project)? {
        let Some(own) = own_root(connection, project)? else {
            return Err(StoreError::RootTaken {
                root: root.into_owned(),
                owner,
            });
        };
        root = own.into();
    }
    connection.execute(
        "INSERT INTO projects \
         (id, name, root, stack, surfaces, max_slots, created_at, updated_at, position) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
         ON CONFLICT (id) DO UPDATE SET name = excluded.name, root = excluded.root, \
         stack = excluded.stack, surfaces = excluded.surfaces, max_slots = excluded.max_slots, \
         updated_at = excluded.updated_at, position = excluded.position",
        params![
            project.id.to_string(),
            project.name,
            root,
            project.stack,
            serde_json::to_string(&project.surfaces)?,
            project.max_slots,
            millis(project.created_at),
            millis(project.updated_at),
            project.position,
        ],
    )?;
    Ok(())
}

pub(super) fn remove(connection: &Connection, id: ProjectId) -> Result<(), StoreError> {
    let id = id.to_string();
    for table in HISTORY {
        connection.execute(
            &format!("DELETE FROM {table} WHERE session_id IN ({OWNED_SESSIONS})"),
            params![id],
        )?;
    }
    super::told::forget_project(connection, &id)?;
    super::queue::forget_project(connection, &id)?;
    super::variants::forget_project(connection, &id)?;
    connection.execute("DELETE FROM sessions WHERE project_id = ?1", params![id])?;
    connection.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn projects_left_in(file: &Path) -> Vec<Project> {
    let left = || -> rusqlite::Result<Vec<Project>> {
        let connection = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS} FROM projects ORDER BY position, created_at, id"
        ))?;
        let rows = statement.query_map([], ProjectRow::read)?;
        Ok(rows
            .map_while(Result::ok)
            .filter_map(|row| row.decode().ok())
            .collect())
    };
    left().unwrap_or_default()
}

impl Store {
    pub fn upsert_project(&self, project: &Project) -> Result<(), StoreError> {
        upsert(&*self.lock()?, project)
    }

    pub fn remove_project(&self, id: ProjectId) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        remove(&transaction, id)?;
        transaction.commit()?;
        self.has_forgotten(&connection);
        Ok(())
    }

    pub fn rehouse_sessions(
        &self,
        id: ProjectId,
        old: &Path,
        new: &Path,
        stay: &[SessionId],
    ) -> Result<usize, StoreError> {
        Ok(self.lock()?.execute(
            "UPDATE sessions SET project_root = ?3 WHERE project_id = ?1 \
             AND rtrim(project_root, '/') = rtrim(?2, '/') \
             AND id NOT IN (SELECT value FROM json_each(?4))",
            params![
                id.to_string(),
                old.to_string_lossy(),
                new.to_string_lossy(),
                serde_json::to_string(stay)?
            ],
        )?)
    }

    pub fn project(&self, id: ProjectId) -> Result<Option<Project>, StoreError> {
        let connection = self.lock()?;
        let row = connection
            .query_row(
                &format!("SELECT {COLUMNS} FROM projects WHERE id = ?1"),
                params![id.to_string()],
                ProjectRow::read,
            )
            .optional()?;
        row.map(ProjectRow::decode).transpose()
    }

    pub fn projects(&self) -> Result<Vec<Project>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS} FROM projects ORDER BY position, created_at, id"
        ))?;
        let rows = statement
            .query_map([], ProjectRow::read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(ProjectRow::decode).collect()
    }
}
