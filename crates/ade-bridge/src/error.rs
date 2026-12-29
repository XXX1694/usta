use std::path::{Path, PathBuf};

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

impl BridgeError {
    pub fn place(&self) -> Option<&Path> {
        match self {
            Self::Settings { path, .. } | Self::NotChanged { path, .. } => Some(path),
            Self::Malformed(_) | Self::Io(_) => None,
        }
    }
}
