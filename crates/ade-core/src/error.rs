use std::io;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid id in column {column}: {source}")]
    InvalidId {
        column: &'static str,
        #[source]
        source: uuid::Error,
    },
    #[error("invalid timestamp {millis} in column {column}")]
    InvalidTimestamp { column: &'static str, millis: i64 },
    #[error("value {0} is not a plain tag")]
    NotATag(String),
    #[error("store lock poisoned")]
    Poisoned,
    #[error("project folder {root} already belongs to project {owner}")]
    RootTaken { root: String, owner: String },
    #[error("database schema version {found} is newer than supported version {supported}")]
    SchemaTooNew { found: u32, supported: u32 },
    #[error(
        "database schema version {found} is older than {supported} and its host still writes it"
    )]
    SchemaOfAnEarlierHost { found: u32, supported: u32 },
    #[error("files: {0}")]
    Files(#[from] io::Error),
    #[error("a copy needs {needs} bytes and was not made")]
    NotCopied {
        needs: u64,
        #[source]
        source: Box<StoreError>,
    },
    #[error("the host: {said}")]
    AtTheHost {
        trouble: StoreTrouble,
        is_damage: bool,
        said: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreTrouble {
    Damaged,
    Newer,
    Full,
    Closed,
    Busy,
    NoRoomForACopy,
    NotCopied,
    HostIsSilent,
    HostIsEarlier,
    HostIsForeign,
    Unknown,
}

impl StoreTrouble {
    pub fn of_the_disk(error: &io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::StorageFull => StoreTrouble::Full,
            io::ErrorKind::PermissionDenied
            | io::ErrorKind::ReadOnlyFilesystem
            | io::ErrorKind::NotFound => StoreTrouble::Closed,
            _ => StoreTrouble::Unknown,
        }
    }

    pub fn may_pass(self) -> bool {
        !matches!(self, StoreTrouble::Damaged | StoreTrouble::Newer)
    }
}

impl StoreError {
    pub fn trouble(&self) -> StoreTrouble {
        use rusqlite::ErrorCode;

        match self {
            StoreError::SchemaTooNew { .. } => StoreTrouble::Newer,
            StoreError::SchemaOfAnEarlierHost { .. } => StoreTrouble::HostIsEarlier,
            StoreError::Files(error) => StoreTrouble::of_the_disk(error),
            StoreError::AtTheHost { trouble, .. } => *trouble,
            StoreError::NotCopied { source, .. } => match source.trouble() {
                StoreTrouble::Full => StoreTrouble::NoRoomForACopy,
                StoreTrouble::Busy => StoreTrouble::Busy,
                _ => StoreTrouble::NotCopied,
            },
            StoreError::InvalidId { .. }
            | StoreError::InvalidTimestamp { .. }
            | StoreError::Json(_) => StoreTrouble::Damaged,
            StoreError::Sqlite(rusqlite::Error::SqliteFailure(failure, _)) => match failure.code {
                ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => StoreTrouble::Damaged,
                ErrorCode::DiskFull => StoreTrouble::Full,
                ErrorCode::CannotOpen | ErrorCode::ReadOnly | ErrorCode::PermissionDenied => {
                    StoreTrouble::Closed
                }
                ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => StoreTrouble::Busy,
                _ => StoreTrouble::Unknown,
            },
            _ => StoreTrouble::Unknown,
        }
    }

    pub fn is_damage_of_the_file(&self) -> bool {
        use rusqlite::ErrorCode;

        matches!(
            self,
            StoreError::Sqlite(rusqlite::Error::SqliteFailure(failure, _))
                if matches!(failure.code, ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
        ) || matches!(
            self,
            StoreError::AtTheHost {
                is_damage: true,
                ..
            }
        )
    }

    pub(crate) fn is_about_the_data(&self) -> bool {
        use rusqlite::ErrorCode;

        match self {
            StoreError::Sqlite(rusqlite::Error::SqliteFailure(failure, _)) => matches!(
                failure.code,
                ErrorCode::ConstraintViolation | ErrorCode::TooBig | ErrorCode::TypeMismatch
            ),
            StoreError::Sqlite(rusqlite::Error::ToSqlConversionFailure(_))
            | StoreError::Json(_)
            | StoreError::NotATag(_) => true,
            _ => false,
        }
    }
}
