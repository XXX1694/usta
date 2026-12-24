use std::cmp::Reverse;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use chrono::{DateTime, NaiveDateTime, Utc};
use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, OpenFlags, ffi, params};

use super::aside::with;
use super::codec::{millis, uncount};
use super::migrations;
use crate::disk;
use crate::error::StoreError;

#[cfg(test)]
mod tests;

const FOLDER: &str = "copies";
const KEPT: usize = 3;
const UNFINISHED: &str = ".part";
const WHEN: &str = "%Y%m%d-%H%M%S-%3f";
const WHOLE: i32 = -1;
const TRIES: u32 = 100;
const PAUSE: Duration = Duration::from_millis(50);
const SPARE: u64 = 16 * 1024 * 1024;
const CHUNK: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreCopy {
    pub file: PathBuf,
    pub taken_at: DateTime<Utc>,
    pub schema: u32,
    pub projects: u64,
    pub sessions: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Since {
    pub begun: u64,
    pub went_on: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WayBack {
    pub copy: StoreCopy,
    pub since: Option<Since>,
}

pub fn way_back(file: &Path) -> Option<WayBack> {
    let copy = Named::beside(file)
        .into_iter()
        .filter_map(|copy| copy.looked_into().ok())
        .find(|copy| copy.schema <= migrations::supported_version())?;
    let since = since(file, copy.taken_at).ok();
    Some(WayBack { copy, since })
}

pub(super) fn before_the_update(
    connection: &Connection,
    file: &Path,
    now: DateTime<Utc>,
) -> Result<(), StoreError> {
    let Some(schema) = migrations::outdated(connection)? else {
        return Ok(());
    };
    let needs = size_of(connection)?;
    let kept = keep(connection, file, schema, needs, now);
    kept.map_err(|source| StoreError::NotCopied {
        needs,
        source: Box::new(source),
    })
}

fn keep(
    connection: &Connection,
    file: &Path,
    schema: u32,
    needs: u64,
    now: DateTime<Utc>,
) -> Result<(), StoreError> {
    let folder = folder_of(file);
    disk::create_own_folder(&folder)?;
    disk::close_folder(&folder)?;
    if disk::free_space(&folder).is_some_and(|free| free < needs.saturating_add(SPARE)) {
        return Err(io::Error::from(io::ErrorKind::StorageFull).into());
    }
    forget_unfinished(&folder)?;
    let place = folder.join(Named::called(file, schema, now));
    let unfinished = with(&place, UNFINISHED);
    let written =
        write(connection, &unfinished).and_then(|()| Ok(settle(&unfinished, file, &place)?));
    if written.is_err() {
        remove(&unfinished)?;
    }
    written
}

fn settle(unfinished: &Path, file: &Path, place: &Path) -> io::Result<()> {
    let known = Named::beside(file).into_iter().next();
    if known.is_some_and(|known| holds_the_same(&known.file, unfinished).unwrap_or(false)) {
        return remove(unfinished);
    }
    fs::rename(unfinished, place)?;
    if let Some(folder) = place.parent() {
        File::open(folder)?.sync_all()?;
    }
    let earlier = Named::beside(file)
        .into_iter()
        .filter(|it| it.file != place);
    for old in earlier.skip(KEPT - 1) {
        remove(&old.file)?;
    }
    Ok(())
}

fn forget_unfinished(folder: &Path) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let left = entry?.path();
        if left.to_string_lossy().ends_with(UNFINISHED) {
            remove(&left)?;
        }
    }
    Ok(())
}

pub(super) fn write(from: &Connection, file: &Path) -> Result<(), StoreError> {
    remove(file)?;
    disk::create_own_file(file)?;
    let mut to = Connection::open(file)?;
    copy_pages(from, &mut to)?;
    to.pragma_update(None, "journal_mode", "DELETE")?;
    to.close().map_err(|(_, error)| error)?;
    Ok(())
}

fn copy_pages(from: &Connection, to: &mut Connection) -> Result<(), StoreError> {
    let copying = Backup::new(from, to)?;
    for _ in 0..TRIES {
        if copying.step(WHOLE)? == StepResult::Done {
            return Ok(());
        }
        thread::sleep(PAUSE);
    }
    let held = ffi::Error::new(ffi::SQLITE_BUSY);
    Err(rusqlite::Error::SqliteFailure(held, None).into())
}

fn size_of(connection: &Connection) -> Result<u64, StoreError> {
    let read = |name| connection.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
    Ok(uncount(read("page_count")?).saturating_mul(uncount(read("page_size")?)))
}

fn since(file: &Path, taken_at: DateTime<Utc>) -> Result<Since, StoreError> {
    let newer = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    Ok(newer.query_row(
        "SELECT count(*) FILTER (WHERE created_at > ?1), \
         count(*) FILTER (WHERE created_at <= ?1 AND updated_at > ?1) FROM sessions",
        params![millis(taken_at)],
        |row| {
            Ok(Since {
                begun: uncount(row.get(0)?),
                went_on: uncount(row.get(1)?),
            })
        },
    )?)
}

fn folder_of(file: &Path) -> PathBuf {
    file.with_file_name(FOLDER)
}

fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn holds_the_same(one: &Path, other: &Path) -> io::Result<bool> {
    if fs::metadata(one)?.len() != fs::metadata(other)?.len() {
        return Ok(false);
    }
    let (mut one, mut other) = (File::open(one)?, File::open(other)?);
    let (mut left, mut right) = (vec![0; CHUNK], vec![0; CHUNK]);
    loop {
        let read = one.read(&mut left)?;
        if read == 0 {
            return Ok(true);
        }
        other.read_exact(&mut right[..read])?;
        if left[..read] != right[..read] {
            return Ok(false);
        }
    }
}

struct Named {
    file: PathBuf,
    taken_at: DateTime<Utc>,
}

impl Named {
    fn called(file: &Path, schema: u32, now: DateTime<Utc>) -> String {
        let (before, after) = around(file);
        format!("{before}{schema}-{}{after}", now.format(WHEN))
    }

    fn beside(file: &Path) -> Vec<Self> {
        let Ok(entries) = fs::read_dir(folder_of(file)) else {
            return Vec::new();
        };
        let mut found: Vec<Self> = entries
            .filter_map(|entry| Self::known(entry.ok()?.path(), file))
            .collect();
        found.sort_by_key(|copy| Reverse(copy.taken_at));
        found
    }

    fn known(copy: PathBuf, file: &Path) -> Option<Self> {
        let (before, after) = around(file);
        let name = copy.file_name()?.to_str()?;
        let told = name.strip_prefix(&before)?.strip_suffix(&after)?;
        let (schema, when) = told.split_once('-')?;
        schema.parse::<u32>().ok()?;
        Some(Self {
            taken_at: NaiveDateTime::parse_from_str(when, WHEN).ok()?.and_utc(),
            file: copy,
        })
    }

    fn looked_into(self) -> Result<StoreCopy, StoreError> {
        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
        let connection = Connection::open_with_flags(&self.file, flags)?;
        let counted = |table: &str| {
            let asked = format!("SELECT count(*) FROM {table}");
            connection.query_row(&asked, [], |row| row.get(0))
        };
        Ok(StoreCopy {
            schema: migrations::current_version(&connection)?,
            projects: uncount(counted("projects")?),
            sessions: uncount(counted("sessions")?),
            taken_at: self.taken_at,
            file: self.file,
        })
    }
}

fn around(file: &Path) -> (String, String) {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let ending = file.extension().unwrap_or_default().to_string_lossy();
    (format!("{stem}-v"), format!(".{ending}"))
}
