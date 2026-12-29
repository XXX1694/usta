use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ade_project::safe::{private_folder, replace_as};
use serde::{Deserialize, Serialize};

use crate::forwarder::Forwarder;

const FOLDER: &str = "before";
const ONLY_THE_PERSON: u32 = 0o600;
const KEPT_WITHOUT_ITS_FOLDER: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const DOOR: &str = "lock";

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Was {
    #[default]
    Unknown,
    Absent {
        folder_too: bool,
    },
    Held(String),
}

impl fmt::Debug for Was {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => to.write_str("Unknown"),
            Self::Absent { folder_too } => write!(to, "Absent, the folder too: {folder_too}"),
            Self::Held(text) => write!(to, "Held {} bytes", text.len()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Excluded {
    pub made: bool,
    pub gap: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Before {
    root: PathBuf,
    pub settings: Was,
    pub excluded: Option<Excluded>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    missed_since: Option<u64>,
}

pub(super) struct Alone {
    _here: MutexGuard<'static, ()>,
    _among_programs: Option<File>,
}

#[derive(Clone, Debug)]
pub(super) struct Shelf {
    folder: PathBuf,
}

impl Shelf {
    pub fn of(forwarder: &Forwarder) -> Self {
        Self {
            folder: forwarder.endpoint.with_file_name(FOLDER),
        }
    }

    pub fn holds(&self, root: &Path) -> Option<Before> {
        let text = fs::read_to_string(self.place_of(root)).ok()?;
        let before: Before = serde_json::from_str(&text).ok()?;
        (before.root == known(root)).then_some(before)
    }

    pub fn keeps(&self, root: &Path, settings: Was, excluded: Option<Excluded>) -> io::Result<()> {
        let before = Before {
            root: known(root),
            settings,
            excluded,
            missed_since: None,
        };
        let text = serde_json::to_string(&before)?;
        private_folder(&self.folder)?;
        replace_as(&self.place_of(root), text.as_bytes(), Some(ONLY_THE_PERSON))
    }

    pub fn forgets(&self, root: &Path) {
        let _ = fs::remove_file(self.place_of(root));
    }

    pub fn notes_the_line(&self, home: &Path, excluded: Excluded) -> io::Result<()> {
        let stood = self.holds(home).map(|old| old.settings);
        self.keeps(home, stood.unwrap_or_default(), Some(excluded))
    }

    pub fn forgets_the_line(&self, home: &Path) {
        let kept = match self.holds(home) {
            Some(old) if old.settings == Was::Unknown => return self.forgets(home),
            Some(old) => self.keeps(home, old.settings, None),
            None => return,
        };
        if let Err(error) = kept {
            tracing::warn!(%error, "the line in git is still noted as Usta's");
        }
    }

    pub fn alone(&self) -> Alone {
        let here = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let among_programs = self.door().ok();
        Alone {
            _here: here,
            _among_programs: among_programs,
        }
    }

    fn door(&self) -> io::Result<File> {
        let door = self.folder.with_extension(DOOR);
        if let Some(folder) = door.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut how = OpenOptions::new();
        let door = how.create(true).truncate(false).write(true).open(door)?;
        door.lock()?;
        Ok(door)
    }

    pub fn forgets_the_gone(&self, now: SystemTime) -> usize {
        let Ok(kept) = fs::read_dir(&self.folder) else {
            return 0;
        };
        let now = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let kept = kept.flatten().map(|entry| entry.path());
        kept.filter(|place| is_long_gone(place, now) == Some(true))
            .filter(|place| fs::remove_file(place).is_ok())
            .count()
    }

    fn place_of(&self, root: &Path) -> PathBuf {
        let known = known(root);
        let name = known
            .as_os_str()
            .as_encoded_bytes()
            .iter()
            .fold(FNV_BASIS, |sum, byte| {
                (sum ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
            });
        self.folder.join(format!("{name:016x}.json"))
    }
}

fn is_long_gone(place: &Path, now: u64) -> Option<bool> {
    let text = fs::read_to_string(place).ok()?;
    let mut before: Before = serde_json::from_str(&text).ok()?;
    let missed = match ade_project::is_gone(&before.root)? {
        true => Some(before.missed_since.unwrap_or(now)),
        false => None,
    };
    if missed != before.missed_since {
        before.missed_since = missed;
        let text = serde_json::to_string(&before).ok()?;
        replace_as(place, text.as_bytes(), Some(ONLY_THE_PERSON)).ok()?;
    }
    let gone_for = Duration::from_secs(now.saturating_sub(missed?));
    Some(gone_for > KEPT_WITHOUT_ITS_FOLDER)
}

fn known(root: &Path) -> PathBuf {
    root.canonicalize().unwrap_or_else(|_| root.to_path_buf())
}
