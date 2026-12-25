use std::fs::{self, Metadata, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use crate::apart;
use crate::error::FileError;
use crate::flush::new_file;
use crate::open::{Found, Raw, open, read};
use crate::place::name_for_the_shelf;
use crate::save::{Staged, forget_rules, fresh_name};
use crate::stamp::{Sum, hex, sum};

mod mine;
mod torn;
mod version;
mod writing;

pub use torn::Torn;
use version::Kind;
pub use version::Version;
use writing::{Desk, Entry, Writing};

const ONLY_MINE: u32 = 0o600;
const NAME_OF_THE_PATH: &str = "path";
const LETTERS_OF_A_KEY: usize = 32;
const OF_A_PRIVATE_FILE: &str = "private";
const CLOSEST: Duration = Duration::from_secs(60);
const STILL_WRITTEN: Duration = Duration::from_secs(10);
const LONGEST: Duration = Duration::from_secs(7 * 86_400);
const MOST_BYTES: u64 = 200 * 1024 * 1024;
const BETWEEN_TIDYINGS: Duration = Duration::from_secs(600);

pub struct Kept {
    folder: PathBuf,
    is_private: fn(&Path) -> bool,
    tidied: Mutex<Option<Instant>>,
}

pub(crate) struct Exchanging {
    _writing: Writing,
    pub(crate) fresh: PathBuf,
}

#[derive(Clone, Copy)]
pub(crate) struct Subject<'a> {
    path: &'a Path,
    is_private: bool,
}

impl Subject<'_> {
    pub(crate) fn is_private(&self) -> bool {
        self.is_private
    }
}

impl Kept {
    pub fn new(folder: PathBuf, is_private: fn(&Path) -> bool) -> Self {
        Self {
            folder,
            is_private,
            tidied: Mutex::default(),
        }
    }

    pub fn versions(&self, path: &Path) -> Vec<Version> {
        let path = name_for_the_shelf(path);
        let there = read(&path).ok().map(|there| *there.stamp.sum());
        let mut all = Version::all_in(&self.folder_of(&path));
        all.retain(|version| {
            let is_the_file = there.is_some_and(|sum| version.has_the_sum(&sum));
            version.kind != Kind::Mine || !is_the_file
        });
        all
    }

    pub(crate) fn subject<'a>(&self, asked: &Path, real: &'a Path) -> Subject<'a> {
        Subject {
            path: real,
            is_private: (self.is_private)(asked) || (self.is_private)(real),
        }
    }

    pub(crate) fn is_private(&self, asked: &Path) -> bool {
        self.subject(asked, &name_for_the_shelf(asked)).is_private
    }

    pub fn keep(&self, asked: &Path, bytes: &[u8]) -> io::Result<bool> {
        let path = name_for_the_shelf(asked);
        if self.subject(asked, &path).is_private {
            return Ok(false);
        }
        let known = Version::all_in(&self.folder_of(&path));
        if !known.iter().any(|version| version.is_safe_with(bytes)) {
            self.write(&path, bytes, Kind::Aside)?;
            self.tidy_now_and_then();
        }
        Ok(true)
    }

    pub(crate) fn take(&self, of: Subject<'_>, file: &Path, seen: &Sum) {
        self.receive(of, file, seen, Kind::Saved).ok();
    }

    pub(crate) fn take_aside(&self, of: Subject<'_>, file: &Path, seen: &Sum) {
        self.receive(of, file, seen, Kind::Aside).ok();
    }

    fn receive(&self, of: Subject<'_>, file: &Path, seen: &Sum, kind: Kind) -> io::Result<()> {
        if of.is_private {
            return Ok(());
        }
        self.shelve(&self.made_for(of.path)?, file, seen, kind)
    }

    fn shelve(&self, folder: &Path, file: &Path, seen: &Sum, kind: Kind) -> io::Result<()> {
        let version = Version::free_name(folder, seen, kind);
        if fs::rename(file, &version).is_ok() {
            fs::set_permissions(&version, Permissions::from_mode(ONLY_MINE)).ok();
            forget_rules(&version).ok();
        } else {
            new_file(&version, &fs::read(file)?)?;
        }
        thin_out(folder);
        self.tidy_now_and_then();
        Ok(())
    }

    fn write(&self, path: &Path, bytes: &[u8], kind: Kind) -> io::Result<PathBuf> {
        let folder = self.made_for(path)?;
        let version = Version::free_name(&folder, &sum(bytes), kind);
        new_file(&version, bytes)?;
        thin_out(&folder);
        Ok(version)
    }

    pub(crate) fn exchanging(
        &self,
        of: Subject<'_>,
        staged: Staged,
        disk: &Metadata,
        old: Option<&Sum>,
        new: &Sum,
    ) -> Option<Exchanging> {
        let desk = Desk::ready(&self.folder, &self.key_of(of)).ok()?;
        let fresh = match staged {
            Staged::Beside if of.is_private => return None,
            Staged::Beside => fresh_name(of.path),
            Staged::Apart if desk.is_on_the_disk_of(disk) => desk.fresh(),
            Staged::Apart => return None,
        };
        let entry = Entry {
            path: of.path.to_owned(),
            is_private: of.is_private,
            old: old.copied(),
            new: *new,
            fresh: Some(fresh.clone()),
            copy: None,
        };
        let _writing = desk.begin(&entry).ok()?;
        Some(Exchanging { _writing, fresh })
    }

    pub(crate) fn writing_in_place(
        &self,
        of: Subject<'_>,
        before: &Raw,
        new: &Sum,
    ) -> io::Result<Writing> {
        let desk = Desk::ready(&self.folder, &self.key_of(of))?;
        let copy = if of.is_private {
            new_file(&desk.copy(), &before.bytes)?;
            desk.copy()
        } else {
            self.write(of.path, &before.bytes, Kind::Saved)?
        };
        let entry = Entry {
            path: of.path.to_owned(),
            is_private: of.is_private,
            old: Some(*before.stamp.sum()),
            new: *new,
            fresh: None,
            copy: Some(copy),
        };
        let writing = desk.begin(&entry)?;
        self.tidy_now_and_then();
        Ok(writing)
    }

    fn key_of(&self, of: Subject<'_>) -> String {
        match of.is_private {
            true => OF_A_PRIVATE_FILE.to_owned(),
            false => key(of.path),
        }
    }

    fn folder_of(&self, path: &Path) -> PathBuf {
        self.folder.join(key(path))
    }

    fn made_for(&self, path: &Path) -> io::Result<PathBuf> {
        apart::folder(&self.folder)?;
        let folder = self.folder_of(path);
        if !folder.is_dir() {
            apart::folder(&folder)?;
            let told = path.as_os_str().as_encoded_bytes();
            new_file(&folder.join(NAME_OF_THE_PATH), told)?;
        }
        Ok(folder)
    }

    fn tidy_now_and_then(&self) {
        let mut tidied = self.tidied.lock().unwrap_or_else(PoisonError::into_inner);
        if tidied.is_none_or(|last| last.elapsed() > BETWEEN_TIDYINGS) {
            *tidied = Some(Instant::now());
            self.tidy();
        }
    }

    pub fn tidy(&self) {
        let needed = writing::copies_in_use(&self.folder);
        let mut all: Vec<Version> = folders_in(&self.folder)
            .iter()
            .flat_map(|folder| Version::all_in(folder))
            .filter(|version| !needed.contains(version.file()))
            .collect();
        all.sort_by_key(|version| std::cmp::Reverse(version.at));
        let oldest = SystemTime::now() - LONGEST;
        let mut bytes = 0;
        for version in all {
            if version.kind == Kind::Saved {
                bytes += version.size;
            }
            let is_too_much = version.kind == Kind::Saved && bytes > MOST_BYTES;
            if version.at < oldest || is_too_much {
                fs::remove_file(version.file()).ok();
            }
        }
        for folder in folders_in(&self.folder) {
            if is_a_folder_of_versions(&folder) && Version::all_in(&folder).is_empty() {
                fs::remove_file(folder.join(NAME_OF_THE_PATH)).ok();
                fs::remove_dir(&folder).ok();
            }
        }
    }
}

impl Version {
    pub fn open(&self) -> Result<Found, FileError> {
        open(self.file())
    }
}

fn key(path: &Path) -> String {
    let mut key = hex(&sum(path.as_os_str().as_encoded_bytes()));
    key.truncate(LETTERS_OF_A_KEY);
    key
}

pub(super) fn is_a_key(name: &str) -> bool {
    name.len() == LETTERS_OF_A_KEY && name.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn thin_out(folder: &Path) {
    let now = SystemTime::now();
    let since = |later: SystemTime, earlier| later.duration_since(earlier).unwrap_or_default();
    let mut stays: Option<SystemTime> = None;
    let all = Version::all_in(folder);
    let saved = all.iter().filter(|version| version.kind == Kind::Saved);
    for version in saved.rev() {
        let goes = since(now, version.at) > STILL_WRITTEN
            && stays.is_some_and(|before| since(version.at, before) < CLOSEST)
            && version.is_as_it_was_kept();
        if goes {
            fs::remove_file(version.file()).ok();
        } else {
            stays = Some(version.at);
        }
    }
}

fn is_a_folder_of_versions(folder: &Path) -> bool {
    let name = folder.file_name().and_then(|name| name.to_str());
    name.is_some_and(is_a_key)
}

fn folders_in(folder: &Path) -> Vec<PathBuf> {
    let inside = fs::read_dir(folder).into_iter().flatten().flatten();
    inside
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}
