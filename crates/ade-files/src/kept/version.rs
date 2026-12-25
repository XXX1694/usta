use std::cmp::Reverse;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::open::{Found, Opened, open};
use crate::stamp::{Sum, hex, sum};

const LETTERS_OF_THE_SUM: usize = 16;

#[derive(Clone, Debug)]
pub struct Version {
    pub at: SystemTime,
    pub size: u64,
    pub(super) kind: Kind,
    sum: String,
    file: PathBuf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Saved,
    Aside,
    Mine,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Saved, Self::Aside, Self::Mine];

    pub(super) fn name(self) -> &'static str {
        match self {
            Kind::Saved => "saved",
            Kind::Aside => "aside",
            Kind::Mine => "mine",
        }
    }
}

impl Version {
    pub(super) fn all_in(folder: &Path) -> Vec<Self> {
        let inside = fs::read_dir(folder).into_iter().flatten().flatten();
        let mut all: Vec<Self> = inside.filter_map(|entry| Self::at(entry.path())).collect();
        all.sort_by(|one, other| {
            let key = |version: &Self| (Reverse(version.at), version.file.clone());
            key(one).cmp(&key(other))
        });
        all
    }

    pub(super) fn at(file: PathBuf) -> Option<Self> {
        let (stem, kind) = file.file_name()?.to_str()?.rsplit_once('.')?;
        let kind = Kind::ALL.into_iter().find(|known| known.name() == kind)?;
        let (millis, sum) = stem.split_once('-')?;
        let at = UNIX_EPOCH + Duration::from_millis(millis.parse().ok()?);
        let sum = sum.to_owned();
        Some(Self {
            at,
            size: fs::metadata(&file).ok()?.len(),
            kind,
            sum,
            file,
        })
    }

    pub(super) fn free_name(folder: &Path, sum: &Sum, kind: Kind) -> PathBuf {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let newest = Self::all_in(folder)
            .first()
            .and_then(|version| version.at.duration_since(UNIX_EPOCH).ok());
        let after_the_newest = newest.unwrap_or_default() + Duration::from_millis(1);
        let millis = now.unwrap_or_default().max(after_the_newest).as_millis();
        let sum = &hex(sum)[..LETTERS_OF_THE_SUM];
        folder.join(format!("{millis:013}-{sum}.{}", kind.name()))
    }

    pub fn opened(&self) -> Option<Opened> {
        match open(&self.file) {
            Ok(Found::Text(opened)) => Some(opened),
            _ => None,
        }
    }

    pub(super) fn file(&self) -> &PathBuf {
        &self.file
    }

    pub(super) fn has_the_sum(&self, sum: &Sum) -> bool {
        hex(sum).starts_with(&self.sum)
    }

    pub(super) fn is_safe_with(&self, bytes: &[u8]) -> bool {
        self.kind != Kind::Saved
            && self.size == bytes.len() as u64
            && fs::read(&self.file).is_ok_and(|known| known == bytes)
    }

    pub(super) fn is_as_it_was_kept(&self) -> bool {
        fs::read(&self.file).is_ok_and(|bytes| self.has_the_sum(&sum(&bytes)))
    }
}
