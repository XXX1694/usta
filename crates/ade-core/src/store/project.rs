use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, Row, params};

use super::Store;
use super::codec::{millis, parse_id, timestamp};
use crate::error::StoreError;
use crate::ids::ProjectId;
use crate::project::{Project, Surface};

const COLUMNS: &str = "id, name, root, stack, surfaces, max_slots, created_at, updated_at";

struct ProjectRow {
    id: String,
    name: String,
    root: String,
    stack: Option<String>,
    surfaces: String,
    max_slots: u8,
    created_at: i64,
    updated_at: i64,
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
        })
    }

    fn decode(self) -> Result<Project, StoreError> {
        let surfaces: Vec<Surface> = serde_json::from_str(&self.surfaces)?;
        let mut project = Project::new(self.name, PathBuf::from(self.root))
            .with_id(parse_id("projects.id", &self.id)?)
            .with_surfaces(surfaces)
            .with_max_slots(self.max_slots)
            .with_timestamps(
                timestamp("projects.created_at", self.created_at)?,
                timestamp("projects.updated_at", self.updated_at)?,
            );
        project.stack = self.stack;
        Ok(project)
    }
}

pub(super) fn upsert(connection: &Connection, project: &Project) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO projects (id, name, root, stack, surfaces, max_slots, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
         ON CONFLICT (id) DO UPDATE SET name = excluded.name, root = excluded.root, \
         stack = excluded.stack, surfaces = excluded.surfaces, max_slots = excluded.max_slots, \
         updated_at = excluded.updated_at",
        params![
            project.id.to_string(),
            project.name,
            project.root.to_string_lossy(),
            project.stack,
            serde_json::to_string(&project.surfaces)?,
            project.max_slots,
            millis(project.created_at),
            millis(project.updated_at),
        ],
    )?;
    Ok(())
}

impl Store {
    pub fn upsert_project(&self, project: &Project) -> Result<(), StoreError> {
        upsert(&*self.lock()?, project)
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
            "SELECT {COLUMNS} FROM projects ORDER BY created_at, id"
        ))?;
        let rows = statement
            .query_map([], ProjectRow::read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(ProjectRow::decode).collect()
    }
}
