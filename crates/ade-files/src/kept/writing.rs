use std::collections::HashSet;
use std::fs::{self, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::apart;
use crate::flush;
use crate::stamp::Sum;

const FOLDER: &str = "writing";
const ENTRY: &str = "json";
const FRESH: &str = "fresh";
const LONGEST_WRITING: Duration = Duration::from_secs(600);

static WRITINGS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Entry {
    pub(super) path: PathBuf,
    pub(super) old: Option<Sum>,
    pub(super) new: Option<Sum>,
    pub(super) fresh: Option<PathBuf>,
    pub(super) copy: Option<PathBuf>,
}

pub(super) struct Desk {
    folder: PathBuf,
    name: String,
}

pub(crate) struct Writing {
    entry: Option<PathBuf>,
    ends_by_itself: bool,
}

impl Desk {
    pub(super) fn ready(kept: &Path) -> io::Result<Self> {
        apart::folder(kept)?;
        let folder = kept.join(FOLDER);
        apart::folder(&folder)?;
        let turn = WRITINGS.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            folder,
            name: format!("{}-{turn}", process::id()),
        })
    }

    pub(super) fn is_on_the_disk_of(&self, known: &Metadata) -> bool {
        fs::metadata(&self.folder).is_ok_and(|folder| folder.dev() == known.dev())
    }

    pub(super) fn fresh(&self) -> PathBuf {
        self.folder.join(format!("{}.{FRESH}", self.name))
    }

    pub(super) fn begin(&self, entry: &Entry) -> io::Result<Writing> {
        let path = self.folder.join(format!("{}.{ENTRY}", self.name));
        let in_place = entry.copy.is_some();
        let told = serde_json::to_vec(entry)?;
        if in_place {
            flush::onto_the_disk(&flush::new_file(&path, &told)?)?;
        } else {
            fs::write(&path, told)?;
        }
        Ok(Writing {
            entry: Some(path),
            ends_by_itself: !in_place,
        })
    }
}

impl Writing {
    pub(super) fn of_nothing() -> Self {
        Self {
            entry: None,
            ends_by_itself: true,
        }
    }

    pub(crate) fn ends(mut self) {
        self.ends_by_itself = true;
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        if let Some(entry) = self.entry.take().filter(|_| self.ends_by_itself) {
            fs::remove_file(entry).ok();
        }
    }
}

pub(super) fn all_in(kept: &Path) -> Vec<(PathBuf, Option<Entry>)> {
    let inside = fs::read_dir(kept.join(FOLDER))
        .into_iter()
        .flatten()
        .flatten();
    inside
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|end| end == ENTRY))
        .map(|path| {
            let told = fs::read(&path).ok();
            let entry = told.and_then(|told| serde_json::from_slice(&told).ok());
            (path, entry)
        })
        .collect()
}

pub(super) fn lies_apart(kept: &Path, fresh: &Path) -> bool {
    fresh.parent() == Some(&kept.join(FOLDER)) && fresh.extension().is_some_and(|end| end == FRESH)
}

pub(super) fn copies_in_use(kept: &Path) -> HashSet<PathBuf> {
    all_in(kept)
        .into_iter()
        .filter_map(|(_, entry)| entry?.copy)
        .collect()
}

pub(super) fn is_under_way(entry: &Path) -> bool {
    let writer = entry
        .file_name()
        .and_then(|name| name.to_str()?.split_once('-')?.0.parse().ok());
    let is_young = fs::metadata(entry)
        .and_then(|known| known.modified())
        .is_ok_and(|at| at.elapsed().unwrap_or_default() < LONGEST_WRITING);
    writer.is_some_and(|writer: i32| {
        u32::try_from(writer) == Ok(process::id())
            || (is_young && unsafe { libc::kill(writer, 0) } == 0)
    })
}
