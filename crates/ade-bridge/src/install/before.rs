use std::fmt;
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ade_core::time;
use ade_project::safe::{private_folder, replace_as};
use chrono::TimeDelta;
use serde::{Deserialize, Serialize};

use super::steps::Step;
use crate::error::BridgeError;
use crate::forwarder::Forwarder;

const FOLDER: &str = "before";
pub(super) const ONLY_THE_PERSON: u32 = 0o600;
const KEPT_WITHOUT_ITS_FOLDER: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const MOST_FOR_ONE_LOOK: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const LONGEST_AT_THE_DOOR: TimeDelta = TimeDelta::seconds(10);
const KNOCKS_AGAIN: Duration = Duration::from_millis(10);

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Missed {
    looked: u64,
    lasted: u64,
}

impl Missed {
    fn first(now: u64) -> Self {
        Self {
            looked: now,
            lasted: 0,
        }
    }

    fn again(self, now: u64) -> Self {
        let passed = now.saturating_sub(self.looked);
        Self {
            looked: now,
            lasted: self.lasted + passed.min(MOST_FOR_ONE_LOOK.as_secs()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Before {
    root: PathBuf,
    pub settings: Was,
    pub excluded: Option<Excluded>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    missed: Option<Missed>,
    #[serde(default, skip_serializing)]
    missed_since: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    untold: Vec<Step>,
}

pub(super) struct Alone {
    _among: Option<File>,
    _here: Option<MutexGuard<'static, ()>>,
}

impl Alone {
    pub fn at(door: &Path) -> Result<Self, BridgeError> {
        let among = match File::open(door) {
            Ok(among) => is_let_in(among, door)?,
            Err(_) => None,
        };
        let here = || ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(Self {
            _here: among.is_none().then(here),
            _among: among,
        })
    }
}

fn is_let_in(among: File, door: &Path) -> Result<Option<File>, BridgeError> {
    let came = time::now();
    loop {
        match among.try_lock() {
            Ok(()) => return Ok(Some(among)),
            Err(TryLockError::Error(_)) => return Ok(None),
            Err(TryLockError::WouldBlock) if time::now() - came < LONGEST_AT_THE_DOOR => {
                std::thread::sleep(KNOCKS_AGAIN);
            }
            Err(TryLockError::WouldBlock) => {
                let door = door.to_path_buf();
                return Err(BridgeError::Held { door });
            }
        }
    }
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

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn holds(&self, root: &Path) -> Option<Before> {
        let text = fs::read_to_string(self.place_of(root)).ok()?;
        let before: Before = serde_json::from_str(&text).ok()?;
        (before.root == known(root)).then_some(before)
    }

    pub fn keeps(&self, root: &Path, settings: Was, excluded: Option<Excluded>) -> io::Result<()> {
        let untold = self.still_to_tell(root);
        self.writes(&Before {
            root: known(root),
            settings,
            excluded,
            missed: None,
            missed_since: None,
            untold,
        })
    }

    fn writes(&self, before: &Before) -> io::Result<()> {
        let text = serde_json::to_string(before)?;
        private_folder(&self.folder)?;
        let place = place_in(&self.folder, &before.root);
        replace_as(&place, text.as_bytes(), Some(ONLY_THE_PERSON))
    }

    pub fn still_to_tell(&self, root: &Path) -> Vec<Step> {
        self.holds(root).map(|old| old.untold).unwrap_or_default()
    }

    pub fn owes_the_telling_of(&self, root: &Path, told: &[Step]) {
        let Some(old) = self.holds(root).filter(|_| !told.is_empty()) else {
            return;
        };
        self.tells_later(Before {
            untold: told.to_vec(),
            ..old
        });
    }

    pub fn has_told(&self, root: &Path) {
        let owed = |old: &Before| !old.untold.is_empty();
        if let Some(old) = self.holds(root).filter(owed) {
            self.tells_later(Before {
                untold: Vec::new(),
                ..old
            });
        }
    }

    fn tells_later(&self, before: Before) {
        if let Err(error) = self.writes(&before) {
            tracing::warn!(kind = ?error.kind(), "what Usta still has to tell of a project was not written down");
        }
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
        place_in(&self.folder, root)
    }
}

pub(super) fn place_in(folder: &Path, root: &Path) -> PathBuf {
    let known = known(root);
    let name = known
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .fold(FNV_BASIS, |sum, byte| {
            (sum ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
        });
    folder.join(format!("{name:016x}.json"))
}

fn is_long_gone(place: &Path, now: u64) -> Option<bool> {
    let text = fs::read_to_string(place).ok()?;
    let mut before: Before = serde_json::from_str(&text).ok()?;
    let earlier = before.missed.or(before.missed_since.map(Missed::first));
    let missed = match ade_project::is_gone(&before.root)? {
        true => Some(earlier.map_or(Missed::first(now), |missed| missed.again(now))),
        false => None,
    };
    if missed != before.missed || before.missed_since.is_some() {
        before.missed = missed;
        before.missed_since = None;
        let text = serde_json::to_string(&before).ok()?;
        replace_as(place, text.as_bytes(), Some(ONLY_THE_PERSON)).ok()?;
    }
    let gone_for = Duration::from_secs(missed?.lasted);
    Some(gone_for > KEPT_WITHOUT_ITS_FOLDER)
}

pub(super) fn known(root: &Path) -> PathBuf {
    root.canonicalize().unwrap_or_else(|_| root.to_path_buf())
}
