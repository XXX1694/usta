use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::error::StoreError;
use crate::ids::QueueTaskId;
use crate::queue::{LidHold, PlanSeen, PlanSpent, PlanWindow, QueueRules, QueueRun, QueueSend};
use crate::store::Store;
use crate::store::codec::{decode_tag, encode_tag, millis, optional_id, parse_id, timestamp};

const SENDS: &str = "SELECT key, task_id, run, why, state, prompt_id, planned_at, typed_at, \
    heard_at FROM queue_sends";

type At = Option<chrono::DateTime<chrono::Utc>>;

fn at(row: &Row<'_>, column: &'static str) -> Result<At, StoreError> {
    let told: Option<i64> = row.get(column)?;
    told.map(|told| timestamp(column, told)).transpose()
}

pub(super) fn upsert(connection: &Connection, run: &QueueRun) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO queue_runs (task_id, n, session_id, agent_session, why, began_at, ended_at, \
         exit, dollars, five_from, five_to, week_from, week_to) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13) \
         ON CONFLICT (task_id, n) DO UPDATE SET agent_session = excluded.agent_session, \
         ended_at = excluded.ended_at, exit = excluded.exit, dollars = excluded.dollars, \
         five_from = excluded.five_from, five_to = excluded.five_to, \
         week_from = excluded.week_from, week_to = excluded.week_to",
        params![
            run.task_id.to_string(),
            run.number,
            run.session_id.to_string(),
            run.agent_session,
            encode_tag(&run.why)?,
            millis(run.began_at),
            run.ended_at.map(millis),
            run.exit.as_ref().map(serde_json::to_string).transpose()?,
            run.dollars,
            run.five_hour.from,
            run.five_hour.to,
            run.weekly.from,
            run.weekly.to,
        ],
    )?;
    Ok(())
}

fn read_run(row: &Row<'_>) -> Result<QueueRun, StoreError> {
    let task: String = row.get("task_id")?;
    let session: String = row.get("session_id")?;
    let exit: Option<String> = row.get("exit")?;
    Ok(QueueRun {
        task_id: parse_id("queue_runs.task_id", &task)?,
        number: row.get("n")?,
        session_id: parse_id("queue_runs.session_id", &session)?,
        agent_session: row.get("agent_session")?,
        why: decode_tag(row.get("why")?)?,
        began_at: timestamp("began_at", row.get("began_at")?)?,
        ended_at: at(row, "ended_at")?,
        exit: exit.as_deref().map(serde_json::from_str).transpose()?,
        dollars: row.get("dollars")?,
        five_hour: PlanSpent {
            from: row.get("five_from")?,
            to: row.get("five_to")?,
        },
        weekly: PlanSpent {
            from: row.get("week_from")?,
            to: row.get("week_to")?,
        },
    })
}

pub(super) fn upsert_send(connection: &Connection, send: &QueueSend) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO queue_sends (key, task_id, run, why, state, prompt_id, planned_at, typed_at, \
         heard_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
         ON CONFLICT (key) DO UPDATE SET run = excluded.run, state = excluded.state, \
         prompt_id = excluded.prompt_id, typed_at = excluded.typed_at, \
         heard_at = excluded.heard_at WHERE queue_sends.state NOT IN ('heard', 'by_claude')",
        params![
            send.key,
            send.task_id.map(|task| task.to_string()),
            send.run,
            encode_tag(&send.why)?,
            encode_tag(&send.state)?,
            send.prompt_id,
            millis(send.planned_at),
            send.typed_at.map(millis),
            send.heard_at.map(millis),
        ],
    )?;
    Ok(())
}

fn read_send(row: &Row<'_>) -> Result<QueueSend, StoreError> {
    let task: Option<String> = row.get("task_id")?;
    Ok(QueueSend {
        key: row.get("key")?,
        task_id: optional_id("queue_sends.task_id", task.as_deref())?,
        run: row.get("run")?,
        why: decode_tag(row.get("why")?)?,
        state: decode_tag(row.get("state")?)?,
        prompt_id: row.get("prompt_id")?,
        planned_at: timestamp("planned_at", row.get("planned_at")?)?,
        typed_at: at(row, "typed_at")?,
        heard_at: at(row, "heard_at")?,
    })
}

fn read_all<T>(
    connection: &Connection,
    sql: &str,
    given: &[&dyn rusqlite::ToSql],
    read: impl Fn(&Row<'_>) -> Result<T, StoreError>,
) -> Result<Vec<T>, StoreError> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query(given)?;
    let mut all = Vec::new();
    while let Some(row) = rows.next()? {
        all.push(read(row)?);
    }
    Ok(all)
}

impl Store {
    pub fn runs_of(&self, task: QueueTaskId) -> Result<Vec<QueueRun>, StoreError> {
        let sql = "SELECT task_id, n, session_id, agent_session, why, began_at, ended_at, exit, \
             dollars, five_from, five_to, week_from, week_to FROM queue_runs \
             WHERE task_id = ?1 ORDER BY n";
        read_all(&*self.lock()?, sql, &[&task.to_string()], read_run)
    }

    pub fn sends(&self) -> Result<Vec<QueueSend>, StoreError> {
        let sql = format!("{SENDS} ORDER BY planned_at, key");
        read_all(&*self.lock()?, &sql, &[], read_send)
    }

    pub fn send(&self, key: &str) -> Result<Option<QueueSend>, StoreError> {
        let sql = format!("{SENDS} WHERE key = ?1");
        let mut found = read_all(&*self.lock()?, &sql, &[&key], read_send)?;
        Ok(found.pop())
    }

    pub fn keep_send(&self, send: &QueueSend) -> Result<(), StoreError> {
        upsert_send(&*self.lock()?, send)
    }

    pub fn queue_rules(&self) -> Result<QueueRules, StoreError> {
        let connection = self.lock()?;
        let row = connection
            .query_row(
                "SELECT paused, why, at_once, reserve, spends_until FROM queue_state",
                [],
                |row| {
                    let why: Option<String> = row.get(1)?;
                    let until: Option<i64> = row.get(4)?;
                    Ok((row.get(0)?, why, row.get(2)?, row.get(3)?, until))
                },
            )
            .optional()?;
        let Some((paused, why, at_once, reserve, until)) = row else {
            return Ok(QueueRules::default());
        };
        Ok(QueueRules {
            paused,
            why: why.as_deref().map(serde_json::from_str).transpose()?,
            at_once,
            reserve,
            spends_until: until
                .map(|until| timestamp("spends_until", until))
                .transpose()?,
            lid: LidHold::Rests,
        })
    }

    pub fn keep_queue_rules(&self, rules: &QueueRules) -> Result<(), StoreError> {
        self.lock()?.execute(
            "INSERT OR REPLACE INTO queue_state (only, paused, why, at_once, reserve, \
             spends_until) VALUES (1, ?1, ?2, ?3, ?4, ?5)",
            params![
                rules.paused,
                rules.why.as_ref().map(serde_json::to_string).transpose()?,
                rules.at_once,
                rules.reserve,
                rules.spends_until.map(millis),
            ],
        )?;
        Ok(())
    }

    pub fn plan_seen(&self) -> Result<Vec<PlanSeen>, StoreError> {
        let sql = "SELECT window, used, resets_at, seen_at FROM plan_seen ORDER BY window";
        read_all(&*self.lock()?, sql, &[], |row| {
            let code: String = row.get("window")?;
            Ok(PlanSeen {
                window: PlanWindow::of_code(&code).ok_or(StoreError::NotATag(code))?,
                used: row.get("used")?,
                resets_at: at(row, "resets_at")?,
                seen_at: timestamp("seen_at", row.get("seen_at")?)?,
            })
        })
    }

    pub fn keep_plan_seen(&self, seen: &PlanSeen) -> Result<(), StoreError> {
        self.lock()?.execute(
            "INSERT OR REPLACE INTO plan_seen (window, used, resets_at, seen_at) \
             VALUES (?1, ?2, ?3, ?4)",
            params![
                seen.window.code(),
                seen.used,
                seen.resets_at.map(millis),
                millis(seen.seen_at),
            ],
        )?;
        Ok(())
    }
}
