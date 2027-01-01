use std::path::Path;
use std::thread;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OpenFlags, ffi};

use super::{are_made, forgotten};
use crate::error::StoreError;
use crate::store::codec::uncount;
use crate::store::{Store, copies};
use crate::week::WeekAsk;

const A_COPY_ANSWERS_WITHIN: Duration = Duration::from_millis(250);
const TRIES: u32 = 40;
const PAUSE: Duration = Duration::from_millis(50);
const EMPTY_THE_LOG: &str = "PRAGMA wal_checkpoint(TRUNCATE)";
const STILL_READ: &str = "the log still holds what was forgotten";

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

pub(super) fn in_the_copies(connection: &Connection, ask: &WeekAsk) {
    for copy in copies::kept_beside(connection) {
        let Err(error) = forgets(&copy, ask) else {
            continue;
        };
        tracing::warn!(%error, "a copy of the history cannot forget a week and leaves");
        if let Err(error) = copies::remove(&copy) {
            tracing::warn!(%error, "a copy of the history still holds what was forgotten");
        }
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
    pub(super) fn empties_the_log(&self) -> Result<(), StoreError> {
        for _ in 0..TRIES {
            if is_emptied(&*self.lock()?)? {
                return Ok(());
            }
            thread::sleep(PAUSE);
        }
        let held = ffi::Error::new(ffi::SQLITE_BUSY);
        Err(rusqlite::Error::SqliteFailure(held, Some(STILL_READ.to_owned())).into())
    }
}
