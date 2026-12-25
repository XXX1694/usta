pub(super) mod row;

use chrono::{DateTime, TimeDelta, Utc};
use miniz_oxide::deflate::compress_to_vec_zlib;
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use rusqlite::{Connection, OptionalExtension as _, TransactionBehavior, params};

use super::codec::{bounded, count, millis, uncount};
use super::{Store, copies};
use crate::disk;
use crate::error::StoreError;

const LIGHT: i64 = 512;
const EFFORT: u8 = 6;
const LONGEST: usize = 256 * 1024 * 1024;
const AS_IT_IS: u8 = 0;
const PACKED: u8 = 1;
const GIT: &str = "git ";
const AT_ONCE: usize = 64;
const WORTH_GIVING_BACK: u64 = 4 * 1024 * 1024;
const TENTHS: u64 = 10;
const WRITTEN_BACK_IN_TIME: u64 = 500 * 1024 * 1024;
const OLD: TimeDelta = TimeDelta::days(30);

const OLD_SESSIONS: &str = "SELECT id FROM sessions WHERE updated_at < ?1";
const NEXT_SESSION: &str = "SELECT id FROM sessions WHERE updated_at < ?1 \
     AND (packed_at IS NULL OR packed_at <= updated_at) ORDER BY updated_at, id LIMIT 1";
const FREED: &str = "SELECT COALESCE(SUM(freed), 0) FROM sessions";
const HEAVY: &str = "SELECT started_at, id, payload FROM trace_events WHERE session_id = ?1 \
     AND (started_at, id) > (?2, ?3) AND typeof(payload) = 'text' \
     AND octet_length(payload) >= ?4 \
     ORDER BY started_at, id LIMIT ?5";

#[derive(Debug, thiserror::Error)]
#[error("the details of an event cannot be unpacked")]
struct Garbled;

pub(super) struct Details(pub(super) String);

impl FromSql for Details {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let bytes = match value {
            ValueRef::Text(text) => text.to_vec(),
            ValueRef::Blob([AS_IT_IS, text @ ..]) => text.to_vec(),
            ValueRef::Blob([PACKED, packed @ ..]) => {
                decompress_to_vec_zlib_with_limit(packed, LONGEST).map_err(|_| garbled())?
            }
            ValueRef::Blob(_) => return Err(garbled()),
            _ => return Err(FromSqlError::InvalidType),
        };
        String::from_utf8(bytes).map(Self).map_err(|_| garbled())
    }
}

fn garbled() -> FromSqlError {
    FromSqlError::Other(Box::new(Garbled))
}

fn packed(details: &str) -> Vec<u8> {
    let small = compress_to_vec_zlib(details.as_bytes(), EFFORT);
    let is_worth_it = small.len() < details.len() && details.len() <= LONGEST;
    let (form, body) = match is_worth_it {
        true => (PACKED, small.as_slice()),
        false => (AS_IT_IS, details.as_bytes()),
    };
    let mut whole = Vec::with_capacity(body.len() + 1);
    whole.push(form);
    whole.extend_from_slice(body);
    whole
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packing {
    at: Option<(String, i64, String)>,
    pub events: u64,
    pub before: u64,
    pub after: u64,
}

impl Packing {
    pub fn saved(&self) -> u64 {
        self.before.saturating_sub(self.after)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StoreSize {
    pub history: u64,
    pub old_details: u64,
    pub copies: u64,
}

fn old_since(now: DateTime<Utc>) -> i64 {
    millis(now - OLD)
}

impl Store {
    pub fn pack_old_details(
        &self,
        now: DateTime<Utc>,
        packing: &mut Packing,
    ) -> Result<bool, StoreError> {
        if self.hurry.is_leaving() {
            return Ok(false);
        }
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let next = || {
            let asked = params![old_since(now)];
            let id = transaction.query_row(NEXT_SESSION, asked, |row| row.get(0));
            id.optional()
        };
        let (session, started_at, id) = match packing.at.take() {
            Some(at) => at,
            None => match next()? {
                Some(session) => (session, i64::MIN, String::new()),
                None => return Ok(false),
            },
        };
        let heavy = heavy_in(&transaction, &session, started_at, &id)?;
        let saved_before = packing.saved();
        for (_, id, details) in &heavy {
            let small = packed(&details.0);
            packing.events += 1;
            packing.before += length(&details.0);
            packing.after += length(&small);
            transaction.execute(
                "UPDATE trace_events SET payload = ?2, runs_git = ?3 WHERE id = ?1",
                params![id, small, details.0.contains(GIT)],
            )?;
        }
        transaction.execute(
            "UPDATE sessions SET freed = freed + ?2 WHERE id = ?1",
            params![session, count(packing.saved().saturating_sub(saved_before))],
        )?;
        match heavy.into_iter().nth(AT_ONCE - 1) {
            Some((started_at, id, _)) => packing.at = Some((session, started_at, id)),
            None => {
                transaction.execute(
                    "UPDATE sessions SET packed_at = max(updated_at, ?2) WHERE id = ?1",
                    params![session, millis(now)],
                )?;
            }
        }
        transaction.commit()?;
        Ok(true)
    }

    pub fn give_space_back(&self) -> Result<bool, StoreError> {
        let connection = self.lock()?;
        let whole = copies::size_of(&connection)?;
        let freed: i64 = connection.query_row(FREED, [], |row| row.get(0))?;
        let room = connection.path().and_then(|file| {
            let folder = std::path::Path::new(file).with_file_name("");
            disk::free_space(&folder)
        });
        let space = Space {
            whole,
            unused: copies::free_in(&connection)?,
            freed: uncount(freed),
            room,
        };
        if !space.is_worth_giving_back() {
            return Ok(false);
        }
        let given = self
            .hurry
            .unless_leaving(&connection, || connection.execute_batch("VACUUM"))?;
        if given {
            connection.execute_batch("UPDATE sessions SET freed = 0 WHERE freed > 0")?;
            self.hurry.unless_leaving(&connection, || {
                connection.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
            })?;
        }
        Ok(given)
    }

    pub fn size(&self, now: DateTime<Utc>) -> Result<StoreSize, StoreError> {
        let connection = self.lock()?;
        let old_details: i64 = connection.query_row(
            &format!(
                "SELECT COALESCE(SUM(octet_length(payload)), 0) FROM trace_events \
                 WHERE session_id IN ({OLD_SESSIONS})"
            ),
            params![old_since(now)],
            |row| row.get(0),
        )?;
        Ok(StoreSize {
            history: copies::size_of(&connection)?,
            old_details: uncount(old_details),
            copies: connection
                .path()
                .map_or(0, |file| copies::all_beside(std::path::Path::new(file))),
        })
    }
}

struct Space {
    whole: u64,
    unused: u64,
    freed: u64,
    room: Option<u64>,
}

impl Space {
    fn is_worth_giving_back(&self) -> bool {
        let free = self.unused.saturating_add(self.freed);
        let stays = self.whole.saturating_sub(self.unused);
        let has_room = self
            .room
            .is_none_or(|room| room > self.whole.saturating_mul(2));
        free >= WORTH_GIVING_BACK.max(self.whole / TENTHS)
            && stays <= WRITTEN_BACK_IN_TIME
            && has_room
    }
}

type Heavy = (i64, String, Details);

fn heavy_in(
    connection: &Connection,
    session: &str,
    started_at: i64,
    id: &str,
) -> Result<Vec<Heavy>, StoreError> {
    let mut asked = connection.prepare_cached(HEAVY)?;
    let rows = asked.query_map(
        params![session, started_at, id, LIGHT, bounded(AT_ONCE)],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn length(bytes: impl AsRef<[u8]>) -> u64 {
    u64::try_from(bytes.as_ref().len()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;
