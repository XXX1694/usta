use std::cmp::Reverse;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};
use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, OpenFlags, ffi, params};

use super::aside::{HALF_WRITTEN, with};
use super::codec::{millis, uncount};
use super::migrations;
use crate::disk;
use crate::error::StoreError;
use crate::time;

#[cfg(test)]
mod tests;

const FOLDER: &str = "copies";
const KEPT: usize = 3;
const LASTS: TimeDelta = TimeDelta::days(30);
const UNFINISHED: &str = ".part";
const WHEN: &str = "%Y%m%d-%H%M%S-%3f";
const WHOLE: i32 = -1;
const WHOLE_BASE: &str = "ok";
const TRIES: u32 = 100;
const PAUSE: Duration = Duration::from_millis(50);
const SPARE: u64 = 16 * 1024 * 1024;
const CHUNK: usize = 1024 * 1024;
const HEAD: usize = 100;
const OF_THE_FILE_ALONE: [Range<usize>; 4] = [18..20, 24..28, 40..44, 92..100];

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
    let mut copies = Named::beside(file).into_iter();
    let copy = copies.find_map(|copy| copy.looked_into().ok().flatten())?;
    let since = since(file, copy.taken_at).ok();
    Some(WayBack { copy, since })
}

pub(super) fn before_the_update(
    connection: Connection,
    file: &Path,
    now: DateTime<Utc>,
    begins: &mut dyn FnMut(),
) -> Result<Connection, StoreError> {
    let Some(schema) = migrations::outdated(&connection)? else {
        return Ok(connection);
    };
    let needs = size_of(&connection)?.saturating_add(SPARE);
    forget_unfinished(file)
        .map_err(StoreError::from)
        .and_then(|()| match compared(connection, file, schema)? {
            (connection, true) => Ok(connection),
            (connection, false) => {
                begins();
                keep(&connection, file, schema, needs, now)?;
                Ok(connection)
            }
        })
        .map_err(|source| StoreError::NotCopied {
            needs,
            source: Box::new(source),
        })
}

fn compared(
    connection: Connection,
    file: &Path,
    schema: u32,
) -> Result<(Connection, bool), StoreError> {
    let last = Named::beside(file).into_iter().next();
    let Some(last) = last.filter(|last| last.schema == schema) else {
        return Ok((connection, false));
    };
    if !stands_in_one_file(&connection) {
        return Ok((connection, false));
    }
    match connection.close() {
        Err((connection, _)) => Ok((connection, false)),
        Ok(()) => {
            let is_the_same = holds_the_same(file, &last.file).unwrap_or(false);
            Ok((super::opened(file)?, is_the_same))
        }
    }
}

fn stands_in_one_file(connection: &Connection) -> bool {
    let busy = connection.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
        row.get::<_, i64>(0)
    });
    busy.is_ok_and(|busy| busy == 0)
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
    look_for_room(&folder, needs)?;
    let place = folder.join(Named::called(file, schema, now));
    let unfinished = with(&place, UNFINISHED);
    let written =
        write(connection, &unfinished).and_then(|()| Ok(settle(&unfinished, file, &place)?));
    if written.is_err() {
        remove(&unfinished)?;
    }
    written
}

fn look_for_room(folder: &Path, needs: u64) -> io::Result<()> {
    match disk::free_space(folder) {
        Some(free) if free < needs => Err(io::ErrorKind::StorageFull.into()),
        _ => Ok(()),
    }
}

pub(super) fn has_room(file: &Path, copy: &Path) -> Result<(), StoreError> {
    let needs = fs::metadata(copy)?.len().saturating_add(SPARE);
    room_beside(file, needs)
}

fn room_beside(file: &Path, needs: u64) -> Result<(), StoreError> {
    let folder = file.with_file_name("");
    look_for_room(&folder, needs).map_err(|full| StoreError::NotCopied {
        needs,
        source: Box::new(full.into()),
    })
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

fn forget_unfinished(file: &Path) -> io::Result<()> {
    for entry in fs::read_dir(folder_of(file)).into_iter().flatten() {
        let left = entry?.path();
        let name = left.to_str().unwrap_or_default();
        let name = name.strip_suffix(HALF_WRITTEN).unwrap_or(name);
        let whole = name.strip_suffix(UNFINISHED);
        if whole.is_some_and(|whole| Named::known(whole.into(), file).is_some()) {
            remove(&left)?;
        }
    }
    Ok(())
}

pub(super) fn write(from: &Connection, file: &Path) -> Result<(), StoreError> {
    remove(file)?;
    disk::create_own_file(file)?;
    let mut to = Connection::open(file)?;
    to.pragma_update(None, "journal_mode", "OFF")?;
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

pub(super) fn size_of(connection: &Connection) -> Result<u64, StoreError> {
    pages_in_bytes(connection, "page_count")
}

pub(super) fn free_in(connection: &Connection) -> Result<u64, StoreError> {
    pages_in_bytes(connection, "freelist_count")
}

fn pages_in_bytes(connection: &Connection, counted: &str) -> Result<u64, StoreError> {
    let read = |name| connection.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
    Ok(uncount(read(counted)?).saturating_mul(uncount(read("page_size")?)))
}

pub(super) fn forget_the_old(connection: &Connection, now: DateTime<Utc>) -> io::Result<()> {
    let Some(file) = file_of(connection) else {
        return Ok(());
    };
    forget(&file, |copy, _| now - copy.taken_at > LASTS)
}

pub(super) fn forget_a_talk(connection: &Connection, now: DateTime<Utc>) -> io::Result<()> {
    let Some(file) = file_of(connection) else {
        return Ok(());
    };
    forget_unfinished(&file)?;
    forget(&file, |copy, is_the_way_back| {
        !is_the_way_back || now - copy.taken_at > LASTS
    })
}

pub(super) fn the_way_back_beside(connection: &Connection, now: DateTime<Utc>) -> Option<PathBuf> {
    let mut copies = Named::beside(&file_of(connection)?).into_iter();
    let kept = copies.find(is_older)?;
    (now - kept.taken_at <= LASTS).then_some(kept.file)
}

fn file_of(connection: &Connection) -> Option<PathBuf> {
    let file = connection.path().filter(|file| !file.is_empty())?;
    Some(PathBuf::from(file))
}

fn is_older(copy: &Named) -> bool {
    copy.schema < migrations::supported_version()
}

fn forget(file: &Path, goes: impl Fn(&Named, bool) -> bool) -> io::Result<()> {
    let copies = Named::beside(file);
    let way_back = copies.iter().position(is_older);
    for (place, copy) in copies.iter().enumerate() {
        if goes(copy, way_back == Some(place)) {
            remove(&copy.file)?;
        }
    }
    Ok(())
}

pub(super) fn all_beside(file: &Path) -> u64 {
    let known = Named::beside(file).into_iter();
    let sizes = known.filter_map(|copy| Some(fs::metadata(copy.file).ok()?.len()));
    sizes.sum()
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

pub(super) fn remove(file: &Path) -> io::Result<()> {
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
    let mut is_the_head = true;
    loop {
        let read = one.read(&mut left)?;
        if read == 0 {
            return Ok(true);
        }
        other.read_exact(&mut right[..read])?;
        if std::mem::take(&mut is_the_head) && read >= HEAD {
            for told in OF_THE_FILE_ALONE {
                left[told.clone()].fill(0);
                right[told].fill(0);
            }
        }
        if left[..read] != right[..read] {
            return Ok(false);
        }
    }
}

struct Named {
    file: PathBuf,
    schema: u32,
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
        let now = time::now();
        found.sort_by_key(|copy| (copy.taken_at > now, Reverse(copy.taken_at)));
        found
    }

    fn known(copy: PathBuf, file: &Path) -> Option<Self> {
        let (before, after) = around(file);
        let name = copy.file_name()?.to_str()?;
        let told = name.strip_prefix(&before)?.strip_suffix(&after)?;
        let (schema, when) = told.split_once('-')?;
        Some(Self {
            schema: schema.parse().ok()?,
            taken_at: NaiveDateTime::parse_from_str(when, WHEN).ok()?.and_utc(),
            file: copy,
        })
    }

    fn looked_into(self) -> Result<Option<StoreCopy>, StoreError> {
        let connection = Connection::open_with_flags(&self.file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let schema = migrations::current_version(&connection)?;
        if schema > migrations::supported_version() {
            return Ok(None);
        }
        is_whole(&connection)?;
        let counted = |table: &str| {
            let asked = format!("SELECT count(*) FROM {table}");
            connection.query_row(&asked, [], |row| row.get(0))
        };
        Ok(Some(StoreCopy {
            schema,
            projects: uncount(counted("projects")?),
            sessions: uncount(counted("sessions")?),
            taken_at: self.taken_at,
            file: self.file,
        }))
    }
}

pub(super) fn is_whole(connection: &Connection) -> Result<(), StoreError> {
    let said: String = connection.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if said == WHOLE_BASE {
        return Ok(());
    }
    let hurt = ffi::Error::new(ffi::SQLITE_CORRUPT);
    Err(rusqlite::Error::SqliteFailure(hurt, Some(said)).into())
}

fn around(file: &Path) -> (String, String) {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let ending = file.extension().unwrap_or_default().to_string_lossy();
    (format!("{stem}-v"), format!(".{ending}"))
}
