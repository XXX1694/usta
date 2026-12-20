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
}
