use std::collections::HashSet;
use std::fs::{self, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::apart;
use crate::flush;
use crate::stamp::Sum;

const FOLDER: &str = "writing";
const ENTRY: &str = "json";
const FRESH: &str = "fresh";
const COPY: &str = "copy";
const LONGEST_WRITING: Duration = Duration::from_secs(600);

static WRITINGS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Entry {
    pub(super) path: PathBuf,
    pub(super) is_private: bool,
    pub(super) old: Option<Sum>,
    pub(super) new: Sum,
    pub(super) fresh: Option<PathBuf>,
    pub(super) copy: Option<PathBuf>,
}

pub(super) struct Desk {
    folder: PathBuf,
    name: String,
}

pub(crate) struct Writing {
    entry: PathBuf,
    secret: Option<PathBuf>,
    ends_by_itself: bool,
}

impl Desk {
    pub(super) fn ready(kept: &Path, key: &str) -> io::Result<Self> {
        apart::folder(kept)?;
        let folder = kept.join(FOLDER);
        apart::folder(&folder)?;
        let turn = WRITINGS.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            folder,
            name: format!("{}-{turn}-{key}", process::id()),
        })
    }

    pub(super) fn is_on_the_disk_of(&self, known: &Metadata) -> bool {
        fs::metadata(&self.folder).is_ok_and(|folder| folder.dev() == known.dev())
    }

    pub(super) fn fresh(&self) -> PathBuf {
        self.folder.join(format!("{}.{FRESH}", self.name))
    }

    pub(super) fn copy(&self) -> PathBuf {
        self.folder.join(format!("{}.{COPY}", self.name))
    }

    pub(super) fn begin(&self, entry: &Entry) -> io::Result<Writing> {
        let path = self.folder.join(format!("{}.{ENTRY}", self.name));
        let in_place = entry.copy.is_some();
        let told = serde_json::to_vec(entry)?;
        let written = flush::new_file(&path, &told)?;
        if in_place {
            flush::onto_the_disk(&written)?;
        }
        Ok(Writing {
            entry: path,
            secret: entry.copy.clone().filter(|_| entry.is_private),
            ends_by_itself: !in_place,
        })
    }
}

impl Writing {
    pub(crate) fn ends(mut self) {
        self.ends_by_itself = true;
    }
}

impl Drop for Writing {
    fn drop(&mut self) {
        if self.ends_by_itself {
            erase(&self.entry, self.secret.as_deref());
        }
    }
}

pub(super) fn erase(entry: &Path, secret: Option<&Path>) {
    for file in secret.into_iter().chain([entry]) {
        fs::remove_file(file).ok();
    }
}

fn files(kept: &Path, end: &str) -> Vec<PathBuf> {
    let inside = fs::read_dir(kept.join(FOLDER)).into_iter().flatten();
    inside
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|known| known == end))
        .collect()
}

pub(super) fn all_in(kept: &Path) -> Vec<(PathBuf, Option<Entry>)> {
    let told = |path: PathBuf| {
        let entry = fs::read(&path).ok();
        let entry = entry.and_then(|told| serde_json::from_slice(&told).ok());
        (path, entry)
    };
    files(kept, ENTRY).into_iter().map(told).collect()
}

pub(super) fn left_without_an_entry(kept: &Path) -> Vec<(PathBuf, String)> {
    let left = [FRESH, COPY].into_iter().flat_map(|end| files(kept, end));
    left.filter(|file| !file.with_extension(ENTRY).exists())
        .map(|file| {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            let key = stem.rsplit_once('-').map_or("", |(_, key)| key).to_owned();
            (file, key)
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
    let Ok(known) = fs::metadata(entry) else {
        return true;
    };
    let writer = entry
        .file_name()
        .and_then(|name| name.to_str()?.split_once('-')?.0.parse().ok());
    let changed = UNIX_EPOCH + Duration::from_secs(known.ctime().try_into().unwrap_or(0));
    let is_young = changed.elapsed().unwrap_or_default() < LONGEST_WRITING;
    writer.is_some_and(|writer: i32| {
        u32::try_from(writer) == Ok(process::id())
            || (is_young && unsafe { libc::kill(writer, 0) } == 0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_that_is_gone_was_ended_by_its_writer_and_an_old_one_was_left() {
        let folder = tempfile::TempDir::new().unwrap();
        let entry = |writer: u32| folder.path().join(format!("{writer}-0-key.json"));
        let (mine, nobody) = (entry(process::id()), entry(999_999));
        assert!(is_under_way(&mine) && is_under_way(&nobody));
        fs::write(&mine, b"{}").unwrap();
        fs::write(&nobody, b"{}").unwrap();
        assert!(is_under_way(&mine) && !is_under_way(&nobody));
    }
}
