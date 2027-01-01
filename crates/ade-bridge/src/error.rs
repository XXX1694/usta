use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("the payload is not a hook event: {0}")]
    Malformed(String),
    #[error("{path} is not a settings file Usta can change: {reason}")]
    Settings { path: PathBuf, reason: String },
    #[error("{path} could not be changed: {reason}")]
    NotChanged { path: PathBuf, reason: String },
    #[error("what stands in the project now could not be kept aside in {path}: {reason}")]
    NotKept { path: PathBuf, reason: String },
    #[error("{path} was not deleted: {reason}")]
    StatesStay { path: PathBuf, reason: String },
    #[error("{path} was not deleted: {stranger} in it was not put there by Usta")]
    HoldsMore { path: PathBuf, stranger: PathBuf },
    #[error("another Usta works in {door} and did not let go of it in time")]
    Held { door: PathBuf },
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

impl BridgeError {
    pub fn place(&self) -> Option<&Path> {
        match self {
            Self::Settings { path, .. }
            | Self::NotChanged { path, .. }
            | Self::NotKept { path, .. }
            | Self::StatesStay { path, .. }
            | Self::HoldsMore { path, .. } => Some(path),
            Self::Malformed(_) | Self::Held { .. } | Self::Io(_) => None,
        }
    }
}
