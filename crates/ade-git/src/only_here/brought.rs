use std::fs::{self, Metadata};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::GitError;
use crate::lease;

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
    pub(crate) fn of(folders: Vec<Folder>) -> Self {
        Self { folders }
    }

    pub(super) fn holds_untouched(&self, path: &Path, meta: &Metadata) -> bool {
        let Some(touched) = Moment::touched(meta) else {
            return false;
        };
        self.folders.iter().any(|folder| {
            path.starts_with(&folder.path) && (folder.from..=folder.until).contains(&touched)
        })
    }
}

pub(crate) fn read(path: &Path) -> Brought {
    fs::read(path)
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default()
}

pub(crate) fn write(path: &Path, brought: &Brought) -> Result<(), GitError> {
    if brought.folders.is_empty() {
        return lease::clear(path);
    }
    let text = serde_json::to_vec(brought).map_err(|error| GitError::Lease {
        path: path.to_path_buf(),
        reason: error.to_string(),
    })?;
    let draft = path.with_extension("json.tmp");
    fs::write(&draft, text)?;
    fs::rename(&draft, path)?;
    Ok(())
}
