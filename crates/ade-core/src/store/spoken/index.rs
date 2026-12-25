use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use rusqlite::{Connection, OptionalExtension as _, TransactionBehavior, params};

use super::told::heard_in;
use crate::error::StoreError;
use crate::store::Store;
use crate::store::codec::{bounded, millis};
use crate::store::details::row;
use crate::trace::TraceEvent;

const NEXT_SESSION: &str =
    "SELECT id FROM sessions WHERE heard = 0 ORDER BY updated_at DESC, id LIMIT 1";
const AFTER: &str = "WHERE session_id = ?1 AND (started_at, id) > (?2, ?3) \
     ORDER BY started_at, id LIMIT ?4";
const KNOWN: &str = "SELECT place, print FROM heard_events WHERE event_id = ?1";
const NEW: &str = "INSERT INTO heard_events (event_id, session_id, at, weight, print) \
     VALUES (?1, ?2, ?3, ?4, ?5)";
const CHANGED: &str = "UPDATE heard_events SET at = ?2, weight = ?3, print = ?4 WHERE place = ?1";
const WORDS: &str = "INSERT OR REPLACE INTO heard_words (rowid, words) VALUES (?1, ?2)";
const MOST_AT_ONCE: usize = 256 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hearing {
    at: Option<(String, i64, String)>,
    pub events: u64,
}

fn print_of(words: &str) -> i64 {
    let mut hasher = DefaultHasher::new();
    words.hash(&mut hasher);
    hasher.finish().cast_signed()
}

pub(in crate::store) fn hear(
    connection: &Connection,
    event: &TraceEvent,
) -> Result<(), StoreError> {
    hear_so_much(connection, event).map(|_| ())
}

fn hear_so_much(connection: &Connection, event: &TraceEvent) -> Result<usize, StoreError> {
    let Some(heard) = heard_in(event) else {
        return Ok(0);
    };
    let words = heard.pieces.join("\n").replace('ё', "е").replace('Ё', "Е");
    let print = print_of(&words);
    let id = event.id.to_string();
    let known: Option<(i64, i64)> = connection
        .prepare_cached(KNOWN)?
        .query_row([&id], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    let at = millis(event.started_at);
    let place = match known {
        Some((_, before)) if before == print => return Ok(words.len()),
        Some((place, _)) => {
            let changed = params![place, at, heard.weight, print];
            connection.prepare_cached(CHANGED)?.execute(changed)?;
            place
        }
        None => {
            let new = params![id, event.session_id.to_string(), at, heard.weight, print];
            if connection.prepare_cached(NEW)?.execute(new)? == 0 {
                return Ok(words.len());
            }
            connection.last_insert_rowid()
        }
    };
    connection
        .prepare_cached(WORDS)?
        .execute(params![place, words])?;
    Ok(words.len())
}

impl Store {
    pub fn hears_everything(&self) -> Result<bool, StoreError> {
        let left: bool = self.lock()?.query_row(
            "SELECT EXISTS (SELECT 1 FROM sessions WHERE heard = 0)",
            [],
            |row| row.get(0),
        )?;
        Ok(!left)
    }

    pub fn hear_older(&self, hearing: &mut Hearing, at_once: usize) -> Result<bool, StoreError> {
        if self.hurry.is_leaving() {
            return Ok(false);
        }
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let next = || {
            let id = transaction.query_row(NEXT_SESSION, [], |row| row.get(0));
            id.optional()
        };
        let (session, at, id) = match hearing.at.take() {
            Some(at) => at,
            None => match next()? {
                Some(session) => (session, i64::MIN, String::new()),
                None => return Ok(false),
            },
        };
        let page = row::legible(
            &transaction,
            AFTER,
            params![session, at, id, bounded(at_once)],
        )?;
        let (mut last, mut goes_on) = (page.last, page.rows == at_once);
        let mut heard = 0;
        for event in &page.events {
            heard += hear_so_much(&transaction, event)?;
            hearing.events += 1;
            if heard >= MOST_AT_ONCE {
                last = Some((millis(event.started_at), event.id.to_string()));
                goes_on = true;
                break;
            }
        }
        match last {
            Some((at, id)) if goes_on => hearing.at = Some((session, at, id)),
            _ => {
                transaction.execute("UPDATE sessions SET heard = 1 WHERE id = ?1", [session])?;
            }
        }
        transaction.commit()?;
        Ok(true)
    }
}
