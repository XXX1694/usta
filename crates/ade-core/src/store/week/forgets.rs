use std::path::Path;
use std::thread;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OpenFlags, ffi};

use super::{are_made, forgotten};
use crate::error::StoreError;
use crate::store::codec::uncount;
use crate::store::{Store, copies};
use crate::time;
use crate::week::WeekAsk;

#[cfg(test)]
mod tests;

const A_COPY_ANSWERS_WITHIN: Duration = Duration::from_millis(250);
const TRIES: u32 = 40;
const PAUSE: Duration = Duration::from_millis(50);
const EMPTY_THE_LOG: &str = "PRAGMA wal_checkpoint(TRUNCATE)";
const STILL_READ: &str = "the log still holds what was forgotten";
const NOT_YET: &str = "the copy kept for the way back cannot forget yet";

fn busy(said: String) -> StoreError {
    let held = ffi::Error::new(ffi::SQLITE_BUSY);
    rusqlite::Error::SqliteFailure(held, Some(said)).into()
}

fn forgets(copy: &Path, ask: &WeekAsk) -> Result<(), StoreError> {
    let kept = Connection::open_with_flags(copy, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    kept.busy_timeout(A_COPY_ANSWERS_WITHIN)?;
    if are_made(&kept)? {
        kept.pragma_update(None, "secure_delete", true)?;
        forgotten(&kept, ask)?;
    }
    kept.close().map_err(|(_, error)| error)?;
    Ok(())
}

fn has_left(copy: &Path, ask: &WeekAsk) -> Result<bool, StoreError> {
    match forgets(copy, ask) {
        Err(error) if error.is_damage_of_the_file() => {
            tracing::warn!(%error, "a copy that is no history leaves with a forgetting");
            copies::remove(copy)?;
            Ok(true)
        }
        told => told.map(|()| false),
    }
}

fn is_emptied(connection: &Connection) -> Result<bool, StoreError> {
    let usual: i64 = connection.pragma_query_value(None, "busy_timeout", |row| row.get(0))?;
    connection.busy_timeout(Duration::ZERO)?;
    let held = connection.query_row(EMPTY_THE_LOG, [], |row| row.get::<_, i64>(0));
    connection.busy_timeout(Duration::from_millis(uncount(usual)))?;
    match held {
        Ok(held) => Ok(held == 0),
        Err(error) => match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Ok(false),
            _ => Err(error.into()),
        },
    }
}

impl Store {
    pub(super) fn forgets_in_the_way_back(&self, ask: &WeekAsk) -> Result<(), StoreError> {
        loop {
            let kept = copies::the_way_back_beside(&*self.lock()?, time::now());
            let Some(copy) = kept else {
                return Ok(());
            };
            let left = has_left(&copy, ask);
            if !left.map_err(|error| busy(format!("{NOT_YET}: {error}")))? {
                return Ok(());
            }
        }
    }

    pub(super) fn empties_the_log(&self) -> Result<(), StoreError> {
        for _ in 0..TRIES {
            if is_emptied(&*self.lock()?)? {
                return Ok(());
            }
            thread::sleep(PAUSE);
        }
        Err(busy(STILL_READ.to_owned()))
    }
}
