use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use ade_project::safe::{private_folder, replace_as};
use serde::{Deserialize, Serialize};

use crate::forwarder::Forwarder;

const FOLDER: &str = "before";
const ONLY_THE_PERSON: u32 = 0o600;
const KEPT_WITHOUT_ITS_FOLDER: Duration = Duration::from_secs(30 * 24 * 60 * 60);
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
        };
        let text = serde_json::to_string(&before)?;
        private_folder(&self.folder)?;
        replace_as(&self.place_of(root), text.as_bytes(), Some(ONLY_THE_PERSON))
    }

    pub fn forgets(&self, root: &Path) {
        let _ = fs::remove_file(self.place_of(root));
    }

    pub fn forgets_the_gone(&self, now: SystemTime) -> usize {
        let Ok(kept) = fs::read_dir(&self.folder) else {
            return 0;
        };
        let is_of_a_gone_folder = |place: &PathBuf| {
            let text = fs::read_to_string(place).ok()?;
            let before: Before = serde_json::from_str(&text).ok()?;
            let written = fs::metadata(place).ok()?.modified().ok()?;
            let is_old = now.duration_since(written).ok()? > KEPT_WITHOUT_ITS_FOLDER;
            Some(is_old && !before.root.exists())
        };
        let gone = kept.flatten().map(|entry| entry.path());
        let gone = gone.filter(|place| is_of_a_gone_folder(place) == Some(true));
        gone.filter(|place| fs::remove_file(place).is_ok()).count()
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

fn known(root: &Path) -> PathBuf {
    root.canonicalize().unwrap_or_else(|_| root.to_path_buf())
}
