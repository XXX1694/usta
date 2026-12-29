use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("the payload is not a hook event: {0}")]
    Malformed(String),
    #[error("{path} is not a settings file Usta can change: {reason}")]
    Settings { path: PathBuf, reason: String },
    #[error("{path} could not be changed: {reason}")]
    NotChanged { path: PathBuf, reason: String },
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
