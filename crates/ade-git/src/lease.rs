use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::GitError;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Lease {
    pub(crate) holder: String,
    pub(crate) branch: String,
    pub(crate) since: u64,
    #[serde(default)]
    pub(crate) nanos: u32,
    #[serde(default)]
    pub(crate) made_its_branch: bool,
}

impl Lease {
    pub(crate) fn new(holder: &str, (branch, made_its_branch): (&str, bool)) -> Self {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::ZERO);
        Lease {
            holder: holder.to_owned(),
            branch: branch.to_owned(),
            since: elapsed.as_secs(),
            nanos: elapsed.subsec_nanos(),
            made_its_branch,
        }
    }

    pub(crate) fn taken_at(&self) -> SystemTime {
        UNIX_EPOCH + Duration::new(self.since, self.nanos)
    }
}

#[derive(Clone, Debug)]
pub struct Holders {
    in_use: Vec<String>,
    idle: Vec<String>,
    seen_at: SystemTime,
}

impl Holders {
    pub fn now(in_use: Vec<String>) -> Self {
        Holders {
            in_use,
            idle: Vec::new(),
            seen_at: SystemTime::now(),
        }
    }

    pub fn resting(mut self, idle: Vec<String>) -> Self {
        self.idle = idle;
        self
    }

    pub(crate) fn rests(&self, lease: &Lease) -> bool {
        self.idle.contains(&lease.holder)
    }

    pub(crate) fn keeps(&self, lease: &Lease) -> bool {
        self.in_use.contains(&lease.holder) || lease.taken_at() >= self.seen_at
    }
}

pub(crate) fn read(path: &Path) -> Result<Option<Lease>, GitError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| GitError::Lease {
            path: path.to_path_buf(),
            reason: error.to_string(),
        })
}

pub(crate) fn write(path: &Path, lease: &Lease) -> Result<(), GitError> {
    let text = serde_json::to_string_pretty(lease).map_err(|error| GitError::Lease {
        path: path.to_path_buf(),
        reason: error.to_string(),
    })?;
    let draft = path.with_extension("lease.tmp");
    fs::write(&draft, text)?;
    fs::rename(&draft, path)?;
    Ok(())
}

pub(crate) fn clear(path: &Path) -> Result<(), GitError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}
