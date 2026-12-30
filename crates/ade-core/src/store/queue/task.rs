use rusqlite::{Connection, Row, named_params};

use super::issues;
use crate::error::StoreError;
use crate::ids::QueueTaskId;
use crate::queue::{AfterRule, OnSchedule, QueuedTask, TaskAfter, TaskCheck, TaskPlace};
use crate::store::codec::{decode_tag, encode_tag, millis, optional_id, parse_id, timestamp};

const COLUMNS: &str = "id, position, project_id, text, place, place_of, check_kind, own_check, \
    after_kind, after_task, after_rule, after_at, model, effort, mode, phone, state, reason, \
    session_id, again_of, continue_at, stops, mended, resets, created_at, changed_at, \
    started_at, ended_at, seen_at, routine_id, due_at";
const UPSERT: &str = "INSERT INTO queue_tasks (id, position, project_id, text, place, place_of, \
    check_kind, own_check, after_kind, after_task, after_rule, after_at, model, effort, mode, \
    phone, state, reason, session_id, again_of, continue_at, stops, mended, resets, created_at, \
    changed_at, started_at, ended_at, seen_at, routine_id, due_at) VALUES (:id, :position, :project_id, :text, \
    :place, :place_of, :check_kind, :own_check, :after_kind, :after_task, :after_rule, \
    :after_at, :model, :effort, :mode, :phone, :state, :reason, :session_id, :again_of, \
    :continue_at, :stops, :mended, :resets, :created_at, :changed_at, :started_at, :ended_at, \
    :seen_at, :routine_id, :due_at) ON CONFLICT (id) DO UPDATE SET position = excluded.position, \
    project_id = excluded.project_id, text = excluded.text, place = excluded.place, \
    place_of = excluded.place_of, check_kind = excluded.check_kind, \
    own_check = excluded.own_check, after_kind = excluded.after_kind, \
    after_task = excluded.after_task, after_rule = excluded.after_rule, \
    after_at = excluded.after_at, model = excluded.model, effort = excluded.effort, \
    mode = excluded.mode, phone = excluded.phone, state = excluded.state, \
    reason = excluded.reason, session_id = excluded.session_id, again_of = excluded.again_of, \
    continue_at = excluded.continue_at, stops = excluded.stops, mended = excluded.mended, \
    resets = excluded.resets, changed_at = excluded.changed_at, \
    started_at = excluded.started_at, ended_at = excluded.ended_at, seen_at = excluded.seen_at, \
    routine_id = excluded.routine_id, due_at = excluded.due_at";

const ON_THE_PHONE: u8 = 1;
const NOT_ON_THE_PHONE: u8 = 2;

struct Place(&'static str, Option<QueueTaskId>);

struct After {
    kind: &'static str,
    task: Option<QueueTaskId>,
    rule: Option<AfterRule>,
    at: Option<i64>,
}

fn phone_of(phone: Option<bool>) -> u8 {
    match phone {
        None => 0,
        Some(true) => ON_THE_PHONE,
        Some(false) => NOT_ON_THE_PHONE,
    }
}

fn phone(written: u8) -> Option<bool> {
    match written {
        ON_THE_PHONE => Some(true),
        NOT_ON_THE_PHONE => Some(false),
        _ => None,
    }
}

fn place_of(place: TaskPlace) -> Place {
    match place {
        TaskPlace::NewCopy => Place("new_copy", None),
        TaskPlace::SameCopy(owner) => Place("same_copy", Some(owner)),
        TaskPlace::Main => Place("main", None),
    }
}

fn check_of(check: &TaskCheck) -> (&'static str, Option<&str>) {
    match check {
        TaskCheck::Project => ("project", None),
        TaskCheck::Own(command) => ("own", Some(command)),
        TaskCheck::None => ("none", None),
    }
}

fn after_of(after: TaskAfter) -> After {
    let nothing = After {
        kind: "now",
        task: None,
        rule: None,
        at: None,
    };
    match after {
        TaskAfter::Now => nothing,
        TaskAfter::Task(task, rule) => After {
            kind: "task",
            task: Some(task),
            rule: Some(rule),
            at: None,
        },
        TaskAfter::Time(at) => After {
            kind: "time",
            at: Some(millis(at)),
            ..nothing
        },
    }
}

pub(super) fn upsert(connection: &Connection, task: &QueuedTask) -> Result<(), StoreError> {
    let Place(place, owner) = place_of(task.place);
    let (check, own) = check_of(&task.check);
    let after = after_of(task.after);
    let reason = task
        .reason
        .as_ref()
        .map(serde_json::to_string)
        .transpose()?;
    connection.execute(
        UPSERT,
        named_params! {
            ":id": task.id.to_string(),
            ":position": task.position,
            ":project_id": task.project_id.to_string(),
            ":text": task.text,
            ":place": place,
            ":place_of": owner.map(|owner| owner.to_string()),
            ":check_kind": check,
            ":own_check": own,
            ":after_kind": after.kind,
            ":after_task": after.task.map(|task| task.to_string()),
            ":after_rule": after.rule.as_ref().map(encode_tag).transpose()?,
            ":after_at": after.at,
            ":model": encode_tag(&task.model)?,
            ":effort": encode_tag(&task.effort)?,
            ":mode": encode_tag(&task.mode)?,
            ":phone": phone_of(task.phone),
            ":state": encode_tag(&task.step)?,
            ":reason": reason,
            ":session_id": task.session_id.map(|session| session.to_string()),
            ":again_of": task.again_of.map(|task| task.to_string()),
            ":continue_at": task.continue_at.map(millis),
            ":stops": task.stops,
            ":mended": task.mended,
            ":resets": task.resets,
            ":created_at": millis(task.created_at),
            ":changed_at": millis(task.changed_at),
            ":started_at": task.started_at.map(millis),
            ":ended_at": task.ended_at.map(millis),
            ":seen_at": task.seen_at.map(millis),
            ":routine_id": task.call.map(|call| call.routine.to_string()),
            ":due_at": task.call.map(|call| millis(call.due)),
        },
    )?;
    issues::keep(connection, task)
}

fn text(row: &Row<'_>, column: &'static str) -> Result<Option<String>, StoreError> {
    Ok(row.get(column)?)
}

fn garbled(column: &'static str, told: &str) -> StoreError {
    StoreError::NotATag(format!("{column}: {told}"))
}

fn at(
    row: &Row<'_>,
    column: &'static str,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, StoreError> {
    let told: Option<i64> = row.get(column)?;
    told.map(|told| timestamp(column, told)).transpose()
}

fn must<T>(column: &'static str, told: Option<T>) -> Result<T, StoreError> {
    told.ok_or_else(|| garbled(column, "nothing"))
}

fn place(row: &Row<'_>) -> Result<TaskPlace, StoreError> {
    let kind: String = row.get("place")?;
    let owner = optional_id("queue_tasks.place_of", text(row, "place_of")?.as_deref())?;
    match kind.as_str() {
        "new_copy" => Ok(TaskPlace::NewCopy),
        "same_copy" => Ok(TaskPlace::SameCopy(must("place_of", owner)?)),
        "main" => Ok(TaskPlace::Main),
        other => Err(garbled("place", other)),
    }
}

fn check(row: &Row<'_>) -> Result<TaskCheck, StoreError> {
    let kind: String = row.get("check_kind")?;
    match kind.as_str() {
        "project" => Ok(TaskCheck::Project),
        "own" => Ok(TaskCheck::Own(must("own_check", text(row, "own_check")?)?)),
        "none" => Ok(TaskCheck::None),
        other => Err(garbled("check_kind", other)),
    }
}

fn after(row: &Row<'_>) -> Result<TaskAfter, StoreError> {
    let kind: String = row.get("after_kind")?;
    match kind.as_str() {
        "now" => Ok(TaskAfter::Now),
        "task" => {
            let before = optional_id(
                "queue_tasks.after_task",
                text(row, "after_task")?.as_deref(),
            )?;
            let rule = must("after_rule", text(row, "after_rule")?)?;
            Ok(TaskAfter::Task(
                must("after_task", before)?,
                decode_tag(rule)?,
            ))
        }
        "time" => Ok(TaskAfter::Time(must("after_at", at(row, "after_at")?)?)),
        other => Err(garbled("after_kind", other)),
    }
}

fn call(row: &Row<'_>) -> Result<Option<OnSchedule>, StoreError> {
    let routine = optional_id(
        "queue_tasks.routine_id",
        text(row, "routine_id")?.as_deref(),
    )?;
    let called = routine.zip(at(row, "due_at")?);
    Ok(called.map(|(routine, due)| OnSchedule { routine, due }))
}

fn read(row: &Row<'_>) -> Result<QueuedTask, StoreError> {
    let id: String = row.get("id")?;
    let project: String = row.get("project_id")?;
    let reason = text(row, "reason")?;
    Ok(QueuedTask {
        id: parse_id("queue_tasks.id", &id)?,
        position: row.get("position")?,
        project_id: parse_id("queue_tasks.project_id", &project)?,
        text: row.get("text")?,
        place: place(row)?,
        check: check(row)?,
        after: after(row)?,
        model: decode_tag(row.get("model")?)?,
        effort: decode_tag(row.get("effort")?)?,
        mode: decode_tag(row.get("mode")?)?,
        phone: phone(row.get("phone")?),
        issue: None,
        step: decode_tag(row.get("state")?)?,
        reason: reason.as_deref().map(serde_json::from_str).transpose()?,
        session_id: optional_id(
            "queue_tasks.session_id",
            text(row, "session_id")?.as_deref(),
        )?,
        again_of: optional_id("queue_tasks.again_of", text(row, "again_of")?.as_deref())?,
        call: call(row)?,
        continue_at: at(row, "continue_at")?,
        stops: row.get("stops")?,
        mended: row.get("mended")?,
        resets: row.get("resets")?,
        created_at: timestamp("created_at", row.get("created_at")?)?,
        changed_at: timestamp("changed_at", row.get("changed_at")?)?,
        started_at: at(row, "started_at")?,
        ended_at: at(row, "ended_at")?,
        seen_at: at(row, "seen_at")?,
    })
}

pub(super) fn all(connection: &Connection) -> Result<Vec<QueuedTask>, StoreError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM queue_tasks ORDER BY position, created_at, id"
    ))?;
    let mut rows = statement.query([])?;
    let mut tasks = Vec::new();
    while let Some(row) = rows.next()? {
        tasks.push(read(row)?);
    }
    issues::join(connection, &mut tasks)?;
    Ok(tasks)
}

pub(super) fn one(
    connection: &Connection,
    column: &'static str,
    value: &str,
) -> Result<Option<QueuedTask>, StoreError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS} FROM queue_tasks WHERE {column} = ?1"
    ))?;
    let mut rows = statement.query([value])?;
    let Some(row) = rows.next()? else {
        return Ok(None);
    };
    let mut task = [read(row)?];
    issues::join(connection, &mut task)?;
    let [task] = task;
    Ok(Some(task))
}
