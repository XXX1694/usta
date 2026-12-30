use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::slice;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OpenFlags};

use super::Store;
use super::aside::{BESIDE, HALF_WRITTEN, free_name, with};
use super::copies;
use super::project::projects_left_in;
use crate::bus::BusEvent;
use crate::error::StoreError;
use crate::ids::SessionId;
use crate::unsent::Unsent;

const FRESH: &str = "-new";
const NOTE: &str = "-kept";
const NO_LOG_BESIDE: &str = "DELETE";

#[derive(Clone, Debug, Default)]
pub struct Held {
    pub events: Vec<BusEvent>,
    pub unsent: HashMap<SessionId, Unsent>,
}

pub fn renew(file: &Path, now: DateTime<Utc>) -> Result<PathBuf, StoreError> {
    prepare(file, &Held::default())?;
    Ok(change_over(file, now)?)
}

pub fn go_back(file: &Path, copy: &Path, now: DateTime<Utc>) -> Result<PathBuf, StoreError> {
    let fresh = cleared(file)?;
    copies::has_room(file, copy)?;
    or_nothing(file, taken_from(copy, &fresh))?;
    Ok(change_over(file, now)?)
}

fn taken_from(copy: &Path, fresh: &Path) -> Result<(), StoreError> {
    let from = Connection::open_with_flags(copy, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    copies::write(&from, fresh)?;
    let store = Store::open_without_a_copy(fresh)?;
    copies::is_whole(&*store.lock()?)?;
    store.closes()
}

fn or_nothing(file: &Path, made: Result<(), StoreError>) -> Result<(), StoreError> {
    if made.is_err()
        && let Err(error) = cleared(file)
    {
        tracing::warn!(%error, "a half made history stays");
    }
    made
}

pub fn left_aside(file: &Path) -> Option<PathBuf> {
    let note = with(file, NOTE);
    let name = fs::read_to_string(&note).ok()?;
    if let Err(error) = fs::remove_file(&note) {
        tracing::warn!(%error, "the note about the old history stays");
    }
    Some(file.with_file_name(name)).filter(|kept| kept.exists())
}

impl Store {
    pub fn renew(
        &self,
        file: &Path,
        mut held: Held,
        now: DateTime<Utc>,
    ) -> Result<PathBuf, StoreError> {
        for (session, words) in self.unsent().unwrap_or_default() {
            held.unsent.entry(session).or_insert(words);
        }
        let mut connection = self.connection.lock().map_err(|_| StoreError::Poisoned)?;
        prepare(file, &held)?;
        self.moves(&mut connection, file, || change_over(file, now))
            .and_then(|kept| {
                drop(connection);
                self.lock().map(|_| kept)
            })
    }

    pub fn change_over(&self, file: &Path, now: DateTime<Utc>) -> Result<PathBuf, StoreError> {
        let mut connection = self.connection.lock().map_err(|_| StoreError::Poisoned)?;
        let kept = self.moves(&mut connection, file, || change_over(file, now))?;
        drop(connection);
        self.lock().map(|_| kept)
    }

    pub fn read_anew(&self, file: &Path) -> Result<(), StoreError> {
        let mut connection = self.connection.lock().map_err(|_| StoreError::Poisoned)?;
        self.moves(&mut connection, file, || Ok(()))?;
        drop(connection);
        self.lock().map(drop)
    }

    fn moves<T>(
        &self,
        connection: &mut Connection,
        file: &Path,
        change: impl FnOnce() -> io::Result<T>,
    ) -> Result<T, StoreError> {
        self.reads_no_more()?;
        *connection = Connection::open_in_memory()?;
        self.is_not_open(file)?;
        Ok(change()?)
    }

    fn is_not_open(&self, file: &Path) -> Result<(), StoreError> {
        let mut not_open = self.not_open.lock().map_err(|_| StoreError::Poisoned)?;
        *not_open = Some(file.to_owned());
        Ok(())
    }

    fn closes(self) -> Result<(), StoreError> {
        drop(self.reader.into_inner().map_err(|_| StoreError::Poisoned)?);
        let connection = self
            .connection
            .into_inner()
            .map_err(|_| StoreError::Poisoned)?;
        connection.pragma_update(None, "journal_mode", NO_LOG_BESIDE)?;
        connection.close().map_err(|(_, error)| error.into())
    }
}

fn cleared(file: &Path) -> io::Result<PathBuf> {
    let fresh = with(file, FRESH);
    remove(&fresh)?;
    for ending in BESIDE.into_iter().chain([HALF_WRITTEN]) {
        remove(&with(&fresh, ending))?;
    }
    Ok(fresh)
}

pub fn prepare(file: &Path, held: &Held) -> Result<(), StoreError> {
    let fresh = cleared(file)?;
    or_nothing(file, begun(file, &fresh, held))
}

fn begun(file: &Path, fresh: &Path, held: &Held) -> Result<(), StoreError> {
    let store = Store::open(fresh)?;
    let left = projects_left_in(file)
        .into_iter()
        .map(|project| BusEvent::Project(Arc::new(project)));
    for event in left.chain(held.events.iter().cloned()) {
        bear(match &event {
            BusEvent::Session(session) => store.keep_marks(session),
            other => store.record(slice::from_ref(other)),
        })?;
    }
    for (session, words) in &held.unsent {
        bear(store.keep_unsent(*session, words))?;
    }
    store.closes()
}

fn bear(kept: Result<(), StoreError>) -> Result<(), StoreError> {
    match kept {
        Err(error) if error.is_about_the_data() => {
            tracing::warn!(%error, "one thing did not come along into the new history");
            Ok(())
        }
        other => other,
    }
}

fn change_over(file: &Path, now: DateTime<Utc>) -> io::Result<PathBuf> {
    let kept = free_name(file, now)?;
    keep_under(file, &kept)?;
    let name = kept.file_name().unwrap_or_default();
    fs::write(with(file, NOTE), name.as_encoded_bytes())?;
    for ending in BESIDE {
        match fs::rename(with(file, ending), with(&kept, ending)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    fs::rename(with(file, FRESH), file)?;
    Ok(kept)
}

fn keep_under(file: &Path, kept: &Path) -> io::Result<()> {
    if fs::hard_link(file, kept).is_ok() {
        return Ok(());
    }
    let copied = fs::copy(file, kept).map(drop);
    if copied.is_err() {
        remove(kept)?;
    }
    copied
}

fn remove(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Project;

    #[test]
    fn a_file_that_does_not_open_at_once_is_opened_later() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("usta.db")).unwrap();
        let place = folder.path().join("later");
        let file = place.join("usta.db");
        store.is_not_open(&file).unwrap();
        let shop = Project::new("shop", "/work/shop");
        assert!(
            store.upsert_project(&shop).is_err(),
            "nothing is lost silently"
        );
        fs::create_dir(&place).unwrap();
        store.upsert_project(&shop).unwrap();
        assert_eq!(Store::open(&file).unwrap().projects().unwrap(), [shop]);
    }

    #[test]
    fn a_new_history_can_begin_when_the_old_one_no_longer_opens() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        let store = Store::open(&folder.path().join("other.db")).unwrap();
        fs::write(&file, "only words, no history. ".repeat(100)).unwrap();
        store.is_not_open(&file).unwrap();
        let shop = Project::new("shop", "/work/shop");
        assert!(store.upsert_project(&shop).is_err());

        let kept = store.renew(&file, Held::default(), Utc::now()).unwrap();

        assert!(fs::read_to_string(kept).unwrap().starts_with("only words"));
        store.upsert_project(&shop).unwrap();
        assert_eq!(Store::open(&file).unwrap().projects().unwrap(), [shop]);
    }
}
