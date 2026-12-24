use std::fs::{self, File, Permissions};
use std::io::{self, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use crate::apart;
use crate::error::FileError;
use crate::open::{Found, Raw, open, read};
use crate::save::{Staged, forget_rules, fresh_name};
use crate::stamp::{Sum, hex, sum};

mod torn;
mod version;
mod writing;

pub use torn::Torn;
use version::Kind;
pub use version::Version;
use writing::{Desk, Entry, Writing};

const ONLY_MINE: u32 = 0o600;
const NAME_OF_THE_PATH: &str = "path";
const LETTERS_OF_A_FOLDER: usize = 32;
const CLOSEST: Duration = Duration::from_secs(60);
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

impl Kept {
    pub fn new(folder: PathBuf, is_private: fn(&Path) -> bool) -> Self {
        Self {
            folder,
            is_private,
            tidied: Mutex::default(),
        }
    }

    pub fn versions(&self, path: &Path) -> Vec<Version> {
        Version::all_in(&self.folder_of(&real(path)))
    }

    pub fn keep(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let path = real(path);
        if (self.is_private)(&path) {
            return Ok(());
        }
        self.write(&path, bytes, Kind::Aside)?;
        self.tidy_now_and_then();
        Ok(())
    }

    pub(crate) fn take(&self, path: &Path, file: &Path) {
        self.receive(path, file, Kind::Saved).ok();
    }

    pub(crate) fn take_aside(&self, path: &Path, file: &Path) {
        self.receive(path, file, Kind::Aside).ok();
    }

    fn receive(&self, path: &Path, file: &Path, kind: Kind) -> io::Result<()> {
        if (self.is_private)(path) {
            return Ok(());
        }
        let raw = read(file)?;
        let folder = self.made_for(path)?;
        let version = Version::free_name(&folder, raw.stamp.sum(), kind);
        if fs::rename(file, &version).is_ok() {
            fs::set_permissions(&version, Permissions::from_mode(ONLY_MINE)).ok();
            forget_rules(&version).ok();
        } else {
            write_own(&version, &raw.bytes)?;
        }
        thin_out(&folder);
        self.tidy_now_and_then();
        Ok(())
    }

    fn write(&self, path: &Path, bytes: &[u8], kind: Kind) -> io::Result<PathBuf> {
        let folder = self.made_for(path)?;
        let version = Version::free_name(&folder, &sum(bytes), kind);
        write_own(&version, bytes)?;
        thin_out(&folder);
        Ok(version)
    }

    pub(crate) fn exchanging(
        &self,
        path: &Path,
        staged: Staged,
        before: &Raw,
        new: &Sum,
    ) -> Option<Exchanging> {
        let told = |sum: &Sum| (!(self.is_private)(path)).then_some(*sum);
        let desk = Desk::ready(&self.folder).ok()?;
        let fresh = match staged {
            Staged::Beside => fresh_name(path),
            Staged::Apart if desk.is_on_the_disk_of(&before.known) => desk.fresh(),
            Staged::Apart => return None,
        };
        let entry = Entry {
            path: path.to_owned(),
            old: told(before.stamp.sum()),
            new: told(new),
            fresh: Some(fresh.clone()),
            copy: None,
        };
        let _writing = desk.begin(&entry).ok()?;
        Some(Exchanging { _writing, fresh })
    }

    pub(crate) fn writing_in_place(
        &self,
        path: &Path,
        before: &Raw,
        new: &Sum,
    ) -> io::Result<Writing> {
        if (self.is_private)(path) {
            return Ok(Writing::of_nothing());
        }
        let copy = self.write(path, &before.bytes, Kind::Saved)?;
        let entry = Entry {
            path: path.to_owned(),
            old: Some(*before.stamp.sum()),
            new: Some(*new),
            fresh: None,
            copy: Some(copy),
        };
        let writing = Desk::ready(&self.folder)?.begin(&entry)?;
        self.tidy_now_and_then();
        Ok(writing)
    }

    fn folder_of(&self, path: &Path) -> PathBuf {
        let name = hex(&sum(path.as_os_str().as_encoded_bytes()));
        self.folder.join(&name[..LETTERS_OF_A_FOLDER])
    }

    fn made_for(&self, path: &Path) -> io::Result<PathBuf> {
        apart::folder(&self.folder)?;
        let folder = self.folder_of(path);
        if !folder.is_dir() {
            apart::folder(&folder)?;
            let told = path.as_os_str().as_encoded_bytes();
            write_own(&folder.join(NAME_OF_THE_PATH), told)?;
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
            bytes += version.size;
            if version.at < oldest || bytes > MOST_BYTES {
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

fn real(path: &Path) -> PathBuf {
    let whole = fs::canonicalize(path).ok();
    whole
        .or_else(|| {
            let folder = fs::canonicalize(path.parent()?).ok()?;
            Some(folder.join(path.file_name()?))
        })
        .unwrap_or_else(|| path.to_owned())
}

fn thin_out(folder: &Path) {
    let versions = Version::all_in(folder);
    if let [_, middle, before, ..] = &versions[..]
        && middle.kind == Kind::Saved
        && middle.at.duration_since(before.at).unwrap_or_default() < CLOSEST
        && middle.is_as_it_was_kept()
    {
        fs::remove_file(middle.file()).ok();
    }
}

fn is_a_folder_of_versions(folder: &Path) -> bool {
    folder.join(NAME_OF_THE_PATH).is_file()
}

fn folders_in(folder: &Path) -> Vec<PathBuf> {
    let inside = fs::read_dir(folder).into_iter().flatten().flatten();
    inside
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

pub(crate) fn write_own(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt as _;

    let mut file = File::options()
        .write(true)
        .create_new(true)
        .mode(ONLY_MINE)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
