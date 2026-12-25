use std::collections::HashMap;

use chrono::{DateTime, Utc};
use rusqlite::params;

use super::Store;
use super::codec::{count, decode_tag, encode_tag, millis, parse_id, uncount};
use crate::error::StoreError;
use crate::forge::{Repair, Try};
use crate::ids::SessionId;

struct Row {
    session: String,
    pr: String,
    counted: i64,
    why_off: Option<String>,
}

impl Store {
    pub fn keep_repair(
        &self,
        session: SessionId,
        repair: &Repair,
        at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let mut connection = self.lock()?;
        let writing = connection.transaction()?;
        let id = session.to_string();
        writing.execute(
            "INSERT INTO forge_watch (session_id, pr, is_on, tries, why_off, on_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
             ON CONFLICT (session_id) DO UPDATE SET pr = excluded.pr, is_on = excluded.is_on, \
             tries = excluded.tries, why_off = excluded.why_off",
            params![
                id,
                serde_json::to_string(&repair.pr)?,
                repair.why_off.is_none(),
                count(repair.counted as u64),
                repair.why_off.as_ref().map(encode_tag).transpose()?,
                millis(at),
            ],
        )?;
        for (number, made) in repair.made.iter().enumerate() {
            writing.execute(
                "INSERT OR IGNORE INTO forge_repairs (key, session_id, checks, try, sent_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    repair.key(&made.head),
                    id,
                    serde_json::to_string(made)?,
                    count(number as u64),
                    millis(at),
                ],
            )?;
        }
        writing.commit()?;
        Ok(())
    }

    pub fn forget_repair(&self, session: SessionId) -> Result<(), StoreError> {
        self.lock()?.execute(
            "DELETE FROM forge_watch WHERE session_id = ?1",
            params![session.to_string()],
        )?;
        Ok(())
    }

    pub fn repairs(&self) -> Result<HashMap<SessionId, Repair>, StoreError> {
        let connection = self.lock()?;
        let mut watched =
            connection.prepare("SELECT session_id, pr, tries, why_off FROM forge_watch")?;
        let rows = watched
            .query_map([], |row| {
                Ok(Row {
                    session: row.get(0)?,
                    pr: row.get(1)?,
                    counted: row.get(2)?,
                    why_off: row.get(3)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut made = connection
            .prepare("SELECT key, checks FROM forge_repairs WHERE session_id = ?1 ORDER BY try")?;
        let mut all = HashMap::new();
        for row in rows {
            let mut repair = Repair::of(serde_json::from_str(&row.pr)?);
            let kept = made
                .query_map([&row.session], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            for (key, checks) in kept {
                let made: Try = serde_json::from_str(&checks)?;
                if repair.key(&made.head) == key {
                    repair.made.push(made);
                }
            }
            repair.counted = uncount(row.counted) as usize;
            repair.why_off = row.why_off.map(decode_tag).transpose()?;
            all.insert(parse_id("forge_watch.session_id", &row.session)?, repair);
        }
        Ok(all)
    }
}
