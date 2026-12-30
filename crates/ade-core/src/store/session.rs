use std::path::PathBuf;

use chrono::DateTime;
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::Store;
use super::codec::{
    count, decode_fact, decode_tag, encode_fact, encode_tag, millis, optional_id, parse_id,
    timestamp, uncount,
};
use super::{spending, worn};
use crate::error::StoreError;
use crate::ids::{ProjectId, SessionId};
use crate::model::Effort;
use crate::session::{DiffStat, TaskSession};
use crate::telemetry::{ContextUsage, PlanUsage};

const COLUMNS: &str = "id, title, prompt, project_root, branch, slot, stage, agent_status, \
     gate_status, permission_mode, diff_added, diff_removed, diff_files, created_at, updated_at, \
     project_id, agent, model, activity, attention, tasks, context_used, context_window, \
     plan_five_hour, plan_weekly, agent_session, transcript, effort, orchestrates, \
     trouble, plan_five_hour_resets, plan_weekly_resets, activity_fact, attention_fact, rested_at, \
     strangers, phone_wanted, phone_seen_at, guest";
const MARKS: &str = "given_title, archived, seen_at";

const LEADS_NOBODY: u8 = 0;
const LEADS_WORKERS: u8 = 1;
const LEADS_BY_SIZE: u8 = 2;

fn leads(session: &TaskSession) -> u8 {
    match (session.orchestrates, session.team_by_size) {
        (false, _) => LEADS_NOBODY,
        (true, false) => LEADS_WORKERS,
        (true, true) => LEADS_BY_SIZE,
    }
}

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
    project_id: Option<String>,
    agent: String,
    model: Option<String>,
    activity: Option<String>,
    attention: Option<String>,
    tasks: String,
    context: Option<(i64, i64)>,
    plan: (Option<u8>, Option<u8>),
    agent_session: Option<String>,
    transcript: Option<String>,
    effort: Option<String>,
    leads: u8,
    trouble: Option<String>,
    plan_resets: (Option<i64>, Option<i64>),
    facts: (Option<String>, Option<String>),
    rested_at: Option<i64>,
    strangers: Option<String>,
    phone_wanted: Option<bool>,
    phone_seen_at: Option<i64>,
    guest: Option<String>,
    given_title: Option<String>,
    archived: bool,
    seen_at: Option<i64>,
}

impl SessionRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        let context_used: Option<i64> = row.get(21)?;
        let context_window: Option<i64> = row.get(22)?;
        let plan_five_hour: Option<u8> = row.get(23)?;
        let plan_weekly: Option<u8> = row.get(24)?;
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
            project_id: row.get(15)?,
            agent: row.get(16)?,
            model: row.get(17)?,
            activity: row.get(18)?,
            attention: row.get(19)?,
            tasks: row.get(20)?,
            context: context_used.zip(context_window),
            plan: (plan_five_hour, plan_weekly),
            agent_session: row.get(25)?,
            transcript: row.get(26)?,
            effort: row.get(27)?,
            leads: row.get(28)?,
            trouble: row.get(29)?,
            plan_resets: (row.get(30)?, row.get(31)?),
            facts: (row.get(32)?, row.get(33)?),
            rested_at: row.get(34)?,
            strangers: row.get(35)?,
            phone_wanted: row.get(36)?,
            phone_seen_at: row.get(37)?,
            guest: row.get(38)?,
            given_title: row.get(39)?,
            archived: row.get(40)?,
            seen_at: row.get(41)?,
        })
    }

    fn decode(self) -> Result<TaskSession, StoreError> {
        let mut session =
            TaskSession::new(self.title, self.prompt, PathBuf::from(self.project_root))
                .with_id(parse_id("sessions.id", &self.id)?)
                .with_agent(decode_tag(self.agent)?)
                .with_stage(decode_tag(self.stage)?)
                .with_agent_status(decode_tag(self.agent_status)?)
                .with_gate_status(decode_tag(self.gate_status)?)
                .with_permission_mode(decode_tag(self.permission_mode)?)
                .with_diff(self.diff)
                .with_tasks(serde_json::from_str(&self.tasks)?)
                .with_timestamps(
                    timestamp("sessions.created_at", self.created_at)?,
                    timestamp("sessions.updated_at", self.updated_at)?,
                );
        session.project_id = optional_id("sessions.project_id", self.project_id.as_deref())?;
        session.branch = self.branch;
        session.slot = self.slot;
        session.model = self.model;
        session.effort = self.effort.as_deref().and_then(Effort::from_level);
        session.orchestrates = self.leads != LEADS_NOBODY;
        session.team_by_size = self.leads == LEADS_BY_SIZE;
        let (activity, attention) = self.facts;
        session.activity = self.activity;
        session.activity_fact = decode_fact(activity.as_deref());
        session.attention = self.attention;
        session.attention_fact = decode_fact(attention.as_deref());
        session.context = self.context.map(|(used, window)| ContextUsage {
            used_tokens: uncount(used),
            window_tokens: uncount(window),
        });
        let (five_hour_resets, weekly_resets) = self.plan_resets;
        let (five_hour, weekly) = self.plan;
        let is_told = five_hour.is_some() || weekly.is_some();
        session.plan = is_told.then(|| PlanUsage {
            five_hour_percent: five_hour,
            weekly_percent: weekly,
            five_hour_resets_at: five_hour_resets.and_then(DateTime::from_timestamp_millis),
            weekly_resets_at: weekly_resets.and_then(DateTime::from_timestamp_millis),
        });
        session.trouble = self
            .trouble
            .and_then(|trouble| serde_json::from_str(&trouble).ok());
        session.strangers = self
            .strangers
            .and_then(|strangers| serde_json::from_str(&strangers).ok());
        session.guest = self
            .guest
            .and_then(|guest| serde_json::from_str(&guest).ok());
        session.agent_session = self.agent_session;
        session.transcript = self.transcript.map(PathBuf::from);
        if let Some(given) = self.given_title {
            session.rename(given);
        }
        session.archived = self.archived;
        session.rested_at = self.rested_at.and_then(DateTime::from_timestamp_millis);
        session.phone.wanted = self.phone_wanted;
        session.phone.seen_at = self.phone_seen_at.and_then(DateTime::from_timestamp_millis);
        session.seen_at = self.seen_at.and_then(DateTime::from_timestamp_millis);
        Ok(session)
    }
}

pub(super) fn upsert(connection: &Connection, session: &TaskSession) -> Result<(), StoreError> {
    connection.execute(
        &format!(
            "INSERT INTO sessions ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, \
             ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, \
             ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39) \
             ON CONFLICT (id) DO UPDATE SET title = excluded.title, prompt = excluded.prompt, \
             project_root = excluded.project_root, branch = excluded.branch, \
             slot = excluded.slot, stage = excluded.stage, \
             agent_status = excluded.agent_status, gate_status = excluded.gate_status, \
             permission_mode = excluded.permission_mode, diff_added = excluded.diff_added, \
             diff_removed = excluded.diff_removed, diff_files = excluded.diff_files, \
             updated_at = excluded.updated_at, project_id = excluded.project_id, \
             agent = excluded.agent, model = excluded.model, activity = excluded.activity, \
             attention = excluded.attention, tasks = excluded.tasks, \
             context_used = excluded.context_used, context_window = excluded.context_window, \
             plan_five_hour = excluded.plan_five_hour, plan_weekly = excluded.plan_weekly, \
             agent_session = excluded.agent_session, transcript = excluded.transcript, \
             effort = excluded.effort, orchestrates = excluded.orchestrates, \
             trouble = excluded.trouble, \
             plan_five_hour_resets = excluded.plan_five_hour_resets, \
             plan_weekly_resets = excluded.plan_weekly_resets, \
             activity_fact = excluded.activity_fact, \
             attention_fact = excluded.attention_fact, \
             rested_at = excluded.rested_at, \
             strangers = excluded.strangers, \
             phone_wanted = excluded.phone_wanted, phone_seen_at = excluded.phone_seen_at, \
             guest = excluded.guest, \
             archived = CASE WHEN excluded.agent_status IN ('done', 'failed') \
             THEN sessions.archived ELSE 0 END"
        ),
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
            session.project_id.map(|id| id.to_string()),
            encode_tag(&session.agent)?,
            session.model,
            session.activity,
            session.attention,
            serde_json::to_string(&session.tasks)?,
            session.context.map(|context| count(context.used_tokens)),
            session.context.map(|context| count(context.window_tokens)),
            session.plan.and_then(|plan| plan.five_hour_percent),
            session.plan.and_then(|plan| plan.weekly_percent),
            session.agent_session,
            session
                .transcript
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned()),
            session.effort.map(Effort::level),
            leads(session),
            session
                .trouble
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?,
            session
                .plan
                .and_then(|plan| plan.five_hour_resets_at)
                .map(millis),
            session
                .plan
                .and_then(|plan| plan.weekly_resets_at)
                .map(millis),
            encode_fact(session.activity_fact.as_ref())?,
            encode_fact(session.attention_fact.as_ref())?,
            session.rested_at.map(millis),
            session
                .strangers
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?,
            session.phone.wanted,
            session.phone.seen_at.map(millis),
            session
                .guest
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?,
        ],
    )?;
    spending::note(connection, session)
}

impl Store {
    pub fn upsert_session(&self, session: &TaskSession) -> Result<(), StoreError> {
        upsert(&*self.lock()?, session)
    }

    pub fn session(&self, id: SessionId) -> Result<Option<TaskSession>, StoreError> {
        let connection = self.lock()?;
        let row = connection
            .query_row(
                &format!("SELECT {COLUMNS}, {MARKS} FROM sessions WHERE id = ?1"),
                params![id.to_string()],
                SessionRow::read,
            )
            .optional()?;
        let mut found = row.map(SessionRow::decode).transpose()?;
        worn::wear(&connection, found.as_mut_slice())?;
        Ok(found)
    }

    pub fn sessions(&self) -> Result<Vec<TaskSession>, StoreError> {
        self.query_sessions("", params![])
    }

    pub fn project_sessions(&self, project_id: ProjectId) -> Result<Vec<TaskSession>, StoreError> {
        self.query_sessions("WHERE project_id = ?1", params![project_id.to_string()])
    }

    pub(super) fn query_sessions(
        &self,
        filter: &str,
        arguments: &[&dyn rusqlite::ToSql],
    ) -> Result<Vec<TaskSession>, StoreError> {
        let connection = self.lock()?;
        read_sessions(&connection, filter, arguments)
    }
}

fn read_sessions(
    connection: &Connection,
    filter: &str,
    arguments: &[&dyn rusqlite::ToSql],
) -> Result<Vec<TaskSession>, StoreError> {
    let order = "ORDER BY updated_at DESC, id DESC";
    let limit = filter.find("LIMIT").unwrap_or(filter.len());
    let (filter, limit) = filter.split_at(limit);
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS}, {MARKS} FROM sessions {filter} {order} {limit}"
    ))?;
    let rows = statement
        .query_map(arguments, SessionRow::read)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let read = rows.into_iter().map(SessionRow::decode);
    let mut read = read.collect::<Result<Vec<_>, StoreError>>()?;
    worn::wear(connection, &mut read)?;
    Ok(read)
}
