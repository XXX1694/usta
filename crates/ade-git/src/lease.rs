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
}

impl Lease {
    pub(crate) fn new(holder: &str, branch: &str) -> Self {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        Lease {
            holder: holder.to_owned(),
            branch: branch.to_owned(),
            since,
        }
    }

    pub(crate) fn taken_at(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(self.since)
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
