use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, Metadata};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ade_core::disk;
use serde::{Deserialize, Serialize};

use crate::error::GitError;
use crate::include::Print;
use crate::lease;

pub(crate) const RECORD: &str = "brought.json";
const BESIDE_A_BASE: [&str; 4] = ["", "-wal", "-shm", "-journal"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Moment {
    seconds: i64,
    nanos: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Folder {
    path: String,
    from: Moment,
    until: Moment,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Brought {
    #[serde(default)]
    folders: Vec<Folder>,
    #[serde(default)]
    pub(crate) files: BTreeMap<String, Print>,
    #[serde(default)]
    bases: BTreeSet<String>,
}

impl Moment {
    pub(crate) fn now() -> Self {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO);
        Self {
            seconds: i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX),
            nanos: i64::from(elapsed.subsec_nanos()),
        }
    }

    #[cfg(unix)]
    pub(super) fn touched(meta: &Metadata) -> Option<Self> {
        use std::os::unix::fs::MetadataExt as _;
        Some(Self {
            seconds: meta.ctime(),
            nanos: meta.ctime_nsec(),
        })
    }

    #[cfg(not(unix))]
    pub(super) fn touched(_: &Metadata) -> Option<Self> {
        None
    }
}

impl Folder {
    pub(crate) fn brought_since(path: &str, from: Moment) -> Self {
        Self {
            path: path.to_owned(),
            from,
            until: Moment::now(),
        }
    }
}

impl Brought {
    pub(crate) fn takes(&mut self, folders: Vec<Folder>) {
        self.folders
            .retain(|known| folders.iter().all(|new| new.path != known.path));
        self.folders.extend(folders);
    }

    pub(super) fn holds_untouched(&self, path: &Path, place: &Path, meta: &Metadata) -> bool {
        self.is_a_base(path) || self.holds_a_file(path, place) || self.holds_a_folder(path, meta)
    }

    fn is_a_base(&self, path: &Path) -> bool {
        let Some(path) = path.to_str().filter(|_| !self.bases.is_empty()) else {
            return false;
        };
        let mut names = BESIDE_A_BASE
            .iter()
            .filter_map(|end| path.strip_suffix(end));
        names.any(|name| self.bases.contains(name))
    }

    pub(crate) fn holds_a_file(&self, path: &Path, place: &Path) -> bool {
        let known = path.to_str().and_then(|path| self.files.get(path));
        known.is_some_and(|known| Print::of(place).is_ok_and(|here| here.as_ref() == Some(known)))
    }

    fn holds_a_folder(&self, path: &Path, meta: &Metadata) -> bool {
        let Some(touched) = Moment::touched(meta) else {
            return false;
        };
        self.folders.iter().any(|folder| {
            path.starts_with(&folder.path) && (folder.from..=folder.until).contains(&touched)
        })
    }
}

pub fn bases_are_given(copy: &Path, bases: &[String]) -> Result<(), GitError> {
    let record = copy.with_extension(RECORD);
    let mut brought = read(&record);
    let bases: BTreeSet<String> = bases.iter().cloned().collect();
    if brought.bases == bases {
        return Ok(());
    }
    brought.bases = bases;
    write(&record, &brought)
}

pub(crate) fn read(path: &Path) -> Brought {
    fs::read(path)
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default()
}

pub(crate) fn write(path: &Path, brought: &Brought) -> Result<(), GitError> {
    let is_empty = brought.folders.is_empty() && brought.files.is_empty();
    if is_empty && brought.bases.is_empty() {
        return lease::clear(path);
    }
    let text = serde_json::to_vec(brought).map_err(|error| GitError::Lease {
        path: path.to_path_buf(),
        reason: error.to_string(),
    })?;
    let draft = path.with_extension("json.tmp");
    disk::create_own_file(&draft)?;
    fs::write(&draft, text)?;
    fs::rename(&draft, path)?;
    Ok(())
}
