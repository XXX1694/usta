use std::collections::HashMap;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, Row, named_params, params};

use super::Store;
use super::codec::{decode_tag, encode_tag, millis, parse_id, timestamp};
use crate::error::StoreError;
use crate::forecast::{PRICES_OF, PlanStep, Prices};
use crate::ids::{ProjectId, VariantGroupId};
use crate::model::ModelChoice;
use crate::queue::{PlanWindow, QueuedTask, TaskCheck};
use crate::variants::{Variant, VariantGroup};

pub(super) const TABLES: &str = include_str!("variants.sql");

const KEEP_GROUP: &str = "INSERT INTO variant_groups (id, project_id, text, base, base_name, \
    check_kind, check_line, begins, state, has_copies, held, is_judged, chosen, chosen_at, \
    keep_until, made_at, expects, came_to) VALUES (:id, :project_id, :text, :base, :base_name, \
    :check_kind, :check_line, :begins, :state, :has_copies, :held, :is_judged, :chosen, \
    :chosen_at, :keep_until, :made_at, :expects, :came_to) \
    ON CONFLICT (id) DO UPDATE SET text = excluded.text, state = excluded.state, \
    has_copies = excluded.has_copies, held = excluded.held, is_judged = excluded.is_judged, \
    chosen = excluded.chosen, chosen_at = excluded.chosen_at, keep_until = excluded.keep_until, \
    came_to = excluded.came_to";
const KEEP_VARIANT: &str = "INSERT INTO variants (group_id, no, task_id, session_id, model, \
    effort, hint, course, proof, kept, folder) VALUES (:group_id, :no, :task_id, :session_id, \
    :model, :effort, :hint, :course, :proof, :kept, :folder) \
    ON CONFLICT (group_id, no) DO UPDATE SET hint = excluded.hint, course = excluded.course, \
    session_id = excluded.session_id, proof = excluded.proof, kept = excluded.kept, \
    folder = excluded.folder";

pub(super) fn forget_project(connection: &Connection, project: &str) -> Result<(), StoreError> {
    connection.execute(
        "DELETE FROM variant_groups WHERE project_id = ?1",
        params![project],
    )?;
    Ok(())
}

fn written<T: serde::Serialize>(value: Option<&T>) -> Result<Option<String>, StoreError> {
    Ok(value.map(serde_json::to_string).transpose()?)
}

fn keep(connection: &Connection, group: &VariantGroup) -> Result<(), StoreError> {
    let (check, line) = match &group.check {
        TaskCheck::Project => ("project", None),
        TaskCheck::Own(line) => ("own", Some(line)),
        TaskCheck::None => ("none", None),
    };
    connection.execute(
        KEEP_GROUP,
        named_params! {
            ":id": group.id.to_string(),
            ":project_id": group.project_id.to_string(),
            ":text": group.text,
            ":base": group.base,
            ":base_name": group.base_name,
            ":check_kind": check,
            ":check_line": line,
            ":begins": encode_tag(&group.begins)?,
            ":state": encode_tag(&group.state)?,
            ":has_copies": group.has_copies,
            ":held": written(group.held.as_ref())?,
            ":is_judged": group.is_judged,
            ":chosen": group.chosen,
            ":chosen_at": group.chosen_at.map(millis),
            ":keep_until": group.keep_until.map(millis),
            ":made_at": millis(group.made_at),
            ":expects": written(group.expects.as_ref())?,
            ":came_to": group.came_to,
        },
    )?;
    for variant in &group.variants {
        connection.execute(
            KEEP_VARIANT,
            named_params! {
                ":group_id": group.id.to_string(),
                ":no": variant.no,
                ":task_id": variant.task.to_string(),
                ":session_id": variant.session.to_string(),
                ":model": encode_tag(&variant.model)?,
                ":effort": encode_tag(&variant.effort)?,
                ":hint": variant.hint,
                ":course": serde_json::to_string(&variant.course)?,
                ":proof": serde_json::to_string(&variant.proof)?,
                ":kept": written(variant.kept.as_ref())?,
                ":folder": serde_json::to_string(&variant.folder)?,
            },
        )?;
    }
    Ok(())
}

fn at(row: &Row<'_>, column: &'static str) -> Result<Option<DateTime<Utc>>, StoreError> {
    let told: Option<i64> = row.get(column)?;
    told.map(|told| timestamp(column, told)).transpose()
}

fn read<T: serde::de::DeserializeOwned>(
    row: &Row<'_>,
    column: &'static str,
) -> Result<Option<T>, StoreError> {
    let told: Option<String> = row.get(column)?;
    Ok(told.as_deref().map(serde_json::from_str).transpose()?)
}

fn check_of(row: &Row<'_>) -> Result<TaskCheck, StoreError> {
    let (kind, line): (String, Option<String>) = (row.get("check_kind")?, row.get("check_line")?);
    match (kind.as_str(), line) {
        ("project", _) => Ok(TaskCheck::Project),
        ("own", Some(line)) => Ok(TaskCheck::Own(line)),
        ("none", _) => Ok(TaskCheck::None),
        _ => Err(StoreError::NotATag(format!("check_kind: {kind}"))),
    }
}

fn group_of(row: &Row<'_>) -> Result<VariantGroup, StoreError> {
    let (id, project): (String, String) = (row.get("id")?, row.get("project_id")?);
    Ok(VariantGroup {
        id: parse_id("variant_groups.id", &id)?,
        project_id: parse_id("variant_groups.project_id", &project)?,
        text: row.get("text")?,
        base: row.get("base")?,
        base_name: row.get("base_name")?,
        check: check_of(row)?,
        begins: decode_tag(row.get("begins")?)?,
        state: decode_tag(row.get("state")?)?,
        has_copies: row.get("has_copies")?,
        held: read(row, "held")?,
        judging: None,
        is_judged: row.get("is_judged")?,
        chosen: row.get("chosen")?,
        chosen_at: at(row, "chosen_at")?,
        keep_until: at(row, "keep_until")?,
        made_at: timestamp("made_at", row.get("made_at")?)?,
        expects: read(row, "expects")?,
        came_to: row.get("came_to")?,
        variants: Vec::new(),
    })
}

fn variant_of(row: &Row<'_>) -> Result<Variant, StoreError> {
    let (task, session): (String, String) = (row.get("task_id")?, row.get("session_id")?);
    let course: String = row.get("course")?;
    Ok(Variant {
        no: row.get("no")?,
        task: parse_id("variants.task_id", &task)?,
        session: parse_id("variants.session_id", &session)?,
        model: decode_tag(row.get("model")?)?,
        effort: decode_tag(row.get("effort")?)?,
        hint: row.get("hint")?,
        course: serde_json::from_str(&course)?,
        proof: read(row, "proof")?.unwrap_or_default(),
        kept: read(row, "kept")?,
        folder: read(row, "folder")?.unwrap_or_default(),
    })
}

fn all<T>(
    connection: &Connection,
    sql: &str,
    given: &[&dyn rusqlite::ToSql],
    read: impl Fn(&Row<'_>) -> Result<T, StoreError>,
) -> Result<Vec<T>, StoreError> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query(given)?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        found.push(read(row)?);
    }
    Ok(found)
}

impl Store {
    pub fn variant_groups(&self) -> Result<Vec<VariantGroup>, StoreError> {
        let connection = self.lock()?;
        let sql = "SELECT id, project_id, text, base, base_name, check_kind, check_line, begins, \
             state, has_copies, held, is_judged, chosen, chosen_at, keep_until, made_at, expects, \
             came_to FROM variant_groups ORDER BY made_at, id";
        let mut groups = all(&connection, sql, &[], group_of)?;
        let sql = "SELECT no, task_id, session_id, model, effort, hint, course, proof, kept, folder \
             FROM variants WHERE group_id = ?1 ORDER BY no";
        for group in &mut groups {
            group.variants = all(&connection, sql, &[&group.id.to_string()], variant_of)?;
        }
        Ok(groups)
    }

    pub fn begin_variants(
        &self,
        group: &VariantGroup,
        tasks: &[QueuedTask],
    ) -> Result<bool, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        let sql = "SELECT EXISTS (SELECT 1 FROM variant_groups WHERE id = ?1)";
        let is_known: bool =
            transaction.query_row(sql, params![group.id.to_string()], |row| row.get(0))?;
        if is_known {
            return Ok(false);
        }
        super::queue::keep_tasks(&transaction, tasks)?;
        keep(&transaction, group)?;
        transaction.commit()?;
        Ok(true)
    }

    pub fn keep_variants(&self, group: &VariantGroup) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        keep(&transaction, group)?;
        Ok(transaction.commit()?)
    }

    pub fn forget_variants(&self, group: VariantGroupId) -> Result<(), StoreError> {
        self.lock()?.execute(
            "DELETE FROM variant_groups WHERE id = ?1",
            params![group.to_string()],
        )?;
        Ok(())
    }

    pub fn keep_plan_step(&self, step: &PlanStep) -> Result<(), StoreError> {
        let connection = self.lock()?;
        connection.execute(
            "DELETE FROM plan_steps WHERE to_at < ?1",
            params![millis(step.to_at - PRICES_OF)],
        )?;
        connection.execute(
            "INSERT OR REPLACE INTO plan_steps (window, from_at, to_at, resets_at, rise, \
             dollars) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                step.window.code(),
                millis(step.from_at),
                millis(step.to_at),
                step.resets_at.map(millis),
                step.rise,
                step.dollars,
            ],
        )?;
        Ok(())
    }

    pub fn plan_steps(&self) -> Result<Vec<PlanStep>, StoreError> {
        let sql = "SELECT window, from_at, to_at, resets_at, rise, dollars FROM plan_steps \
             ORDER BY to_at, window";
        all(&*self.lock()?, sql, &[], |row| {
            let code: String = row.get("window")?;
            Ok(PlanStep {
                window: PlanWindow::of_code(&code).ok_or(StoreError::NotATag(code))?,
                resets_at: at(row, "resets_at")?,
                from_at: timestamp("from_at", row.get("from_at")?)?,
                to_at: timestamp("to_at", row.get("to_at")?)?,
                rise: row.get("rise")?,
                dollars: row.get("dollars")?,
            })
        })
    }

    pub fn prices(
        &self,
        project: ProjectId,
        now: DateTime<Utc>,
    ) -> Result<HashMap<ModelChoice, Prices>, StoreError> {
        let sql = "SELECT task.project_id, task.model, SUM(run.dollars) AS dollars \
             FROM queue_tasks AS task JOIN queue_runs AS run ON run.task_id = task.id \
             WHERE task.state = 'done' AND task.ended_at >= ?1 AND run.dollars IS NOT NULL \
             GROUP BY task.id HAVING SUM(run.dollars) > 0";
        let since = millis(now - PRICES_OF);
        let own = project.to_string();
        let found = all(&*self.lock()?, sql, &[&since], |row| {
            let (of, dollars): (String, f64) = (row.get("project_id")?, row.get("dollars")?);
            Ok((of == own, decode_tag(row.get("model")?)?, dollars))
        })?;
        let mut prices: HashMap<ModelChoice, Prices> = HashMap::new();
        for (is_here, model, dollars) in found {
            let of_the_model = prices.entry(model).or_default();
            of_the_model.everywhere.push(dollars);
            if is_here {
                of_the_model.here.push(dollars);
            }
        }
        Ok(prices)
    }
}
