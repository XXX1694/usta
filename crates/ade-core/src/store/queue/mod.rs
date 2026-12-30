mod issues;
mod routines;
mod runs;
mod task;

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use super::Store;
use crate::error::StoreError;
use crate::ids::{QueueTaskId, RoutineId};
use crate::queue::{Morning, QueueRun, QueueSend, QueuedTask, Routine};

pub(super) const TABLES: &str = include_str!("tables.sql");
pub(super) const ROUTINES: &str = include_str!("routines.sql");

const OVER: &str = "state IN ('done', 'failed', 'stopped', 'skipped')";

pub(super) fn forget_session(connection: &Connection, session: &str) -> Result<(), StoreError> {
    connection.execute(
        &format!("DELETE FROM queue_tasks WHERE session_id = ?1 AND {OVER}"),
        params![session],
    )?;
    issues::forget_those_of_nobody(connection)
}

pub(super) fn forget_project(connection: &Connection, project: &str) -> Result<(), StoreError> {
    for table in ["queue_tasks", "queue_routines"] {
        connection.execute(
            &format!("DELETE FROM {table} WHERE project_id = ?1"),
            params![project],
        )?;
    }
    issues::forget_those_of_nobody(connection)
}

pub(super) fn keep_tasks(connection: &Connection, tasks: &[QueuedTask]) -> Result<(), StoreError> {
    tasks
        .iter()
        .try_for_each(|task| task::upsert(connection, task))
}

impl Store {
    pub fn queue(&self) -> Result<Vec<QueuedTask>, StoreError> {
        task::all(&*self.lock()?)
    }

    pub fn queued(&self, id: QueueTaskId) -> Result<Option<QueuedTask>, StoreError> {
        task::one(&*self.lock()?, "id", &id.to_string())
    }

    pub fn put_in_the_queue(
        &self,
        task: &QueuedTask,
        request: Uuid,
    ) -> Result<QueuedTask, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let request = request.to_string();
        if let Some(known) = task::one(&transaction, "request", &request)? {
            return Ok(known);
        }
        task::upsert(&transaction, task)?;
        transaction.execute(
            "UPDATE queue_tasks SET request = ?2 WHERE id = ?1",
            params![task.id.to_string(), request],
        )?;
        transaction.commit()?;
        Ok(task.clone())
    }

    pub fn put_together_in_the_queue(
        &self,
        tasks: &[QueuedTask],
        request: Uuid,
    ) -> Result<bool, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let request = request.to_string();
        if task::one(&transaction, "request", &request)?.is_some() {
            return Ok(false);
        }
        for task in tasks {
            task::upsert(&transaction, task)?;
        }
        if let Some(first) = tasks.first() {
            transaction.execute(
                "UPDATE queue_tasks SET request = ?2 WHERE id = ?1",
                params![first.id.to_string(), request],
            )?;
        }
        transaction.commit()?;
        Ok(true)
    }

    pub fn keep_queued(
        &self,
        tasks: &[QueuedTask],
        run: Option<&QueueRun>,
        send: Option<&QueueSend>,
    ) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        for task in tasks {
            task::upsert(&transaction, task)?;
        }
        if let Some(run) = run {
            runs::upsert(&transaction, run)?;
        }
        if let Some(send) = send {
            runs::upsert_send(&transaction, send)?;
        }
        Ok(transaction.commit()?)
    }

    pub fn routines(&self) -> Result<Vec<Routine>, StoreError> {
        routines::all(&*self.lock()?)
    }

    pub fn keep_routine(&self, routine: &Routine, called: &[QueuedTask]) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        routines::upsert(&transaction, routine)?;
        for task in called {
            task::upsert(&transaction, task)?;
        }
        Ok(transaction.commit()?)
    }

    pub fn forget_routine(&self, id: RoutineId) -> Result<(), StoreError> {
        routines::remove(&*self.lock()?, id)
    }

    pub fn put_in_order(&self, order: &[QueueTaskId]) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let named: HashSet<QueueTaskId> = order.iter().copied().collect();
        let rest = task::all(&transaction)?;
        let rest = rest.iter().map(|task| task.id);
        let rest = rest.filter(|id| !named.contains(id));
        for (position, id) in order.iter().copied().chain(rest).enumerate() {
            transaction.execute(
                "UPDATE queue_tasks SET position = ?2 WHERE id = ?1",
                params![id.to_string(), super::codec::bounded(position)],
            )?;
        }
        Ok(transaction.commit()?)
    }

    pub fn take_out_of_the_queue(&self, id: QueueTaskId) -> Result<bool, StoreError> {
        let connection = self.lock()?;
        let gone = connection.execute(
            "DELETE FROM queue_tasks WHERE id = ?1",
            params![id.to_string()],
        )?;
        issues::forget_those_of_nobody(&connection)?;
        Ok(gone > 0)
    }

    pub fn next_in_the_queue(&self) -> Result<u32, StoreError> {
        let last: Option<u32> = self
            .lock()?
            .query_row("SELECT max(position) FROM queue_tasks", [], |row| {
                row.get(0)
            })
            .optional()?
            .flatten();
        Ok(last.map_or(0, |last| last + 1))
    }

    pub fn keep_run(&self, run: &QueueRun) -> Result<(), StoreError> {
        runs::upsert(&*self.lock()?, run)
    }

    pub fn keep_morning(&self, morning: &Morning) -> Result<(), StoreError> {
        self.lock()?.execute(
            "UPDATE queue_tasks SET morning = ?2 WHERE id = ?1",
            params![morning.task.to_string(), serde_json::to_string(morning)?],
        )?;
        Ok(())
    }

    pub fn mornings(&self) -> Result<Vec<Morning>, StoreError> {
        let connection = self.lock()?;
        let sql = "SELECT morning FROM queue_tasks WHERE morning IS NOT NULL ORDER BY position";
        let mut statement = connection.prepare(sql)?;
        let told = statement.query_map([], |row| row.get::<_, String>(0))?;
        told.map(|told| Ok(serde_json::from_str(&told?)?)).collect()
    }
}
