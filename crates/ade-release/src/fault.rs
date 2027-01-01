use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elsewhere {
    NoApp,
    Image,
    Moved,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Fault {
    #[error("the download was called off")]
    Cancelled,
    #[error("the download stopped at {at}%")]
    Stopped { at: u8 },
    #[error("GitHub did not give the file")]
    Refused,
    #[error("the file is not the one that was published")]
    Damaged,
    #[error("{} needs {needs} bytes of free space", folder.display())]
    NoRoom { needs: u64, folder: PathBuf },
    #[error("{} cannot be written", folder.display())]
    NoRights { folder: PathBuf },
    #[error("macOS did not let Usta change {}", folder.display())]
    Forbidden { folder: PathBuf },
    #[error("somebody else is updating Usta in {}", folder.display())]
    Taken { folder: PathBuf },
    #[error("Usta does not run from a place where it can be replaced")]
    Elsewhere(Elsewhere),
    #[error("the signature is not Usta's")]
    WrongSignature,
    #[error("the image holds another version than it was published for")]
    AnotherVersion,
    #[error("macOS {needs} is needed")]
    OldMacos { needs: String },
    #[error("the new version does not even begin")]
    DoesNotBegin,
    #[error("{tool} failed")]
    Tool { tool: &'static str },
}

impl Fault {
    pub(crate) fn folder(&self) -> Option<&Path> {
        match self {
            Fault::NoRoom { folder, .. }
            | Fault::NoRights { folder }
            | Fault::Forbidden { folder }
            | Fault::Taken { folder } => Some(folder),
            _ => None,
        }
    }

    pub fn is_of_the_file(&self) -> bool {
        matches!(
            self,
            Fault::Damaged
                | Fault::WrongSignature
                | Fault::AnotherVersion
                | Fault::OldMacos { .. }
                | Fault::DoesNotBegin
        )
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Fault::Cancelled => "cancelled",
            Fault::Stopped { .. } => "stopped",
            Fault::Refused => "refused",
            Fault::Damaged => "damaged",
            Fault::NoRoom { .. } => "no room",
            Fault::NoRights { .. } => "no rights",
            Fault::Forbidden { .. } => "forbidden by macOS",
            Fault::Taken { .. } => "taken",
            Fault::Elsewhere(Elsewhere::NoApp) => "no app",
            Fault::Elsewhere(Elsewhere::Image) => "runs from an image",
            Fault::Elsewhere(Elsewhere::Moved) => "moved by macOS",
            Fault::WrongSignature => "wrong signature",
            Fault::AnotherVersion => "another version",
            Fault::OldMacos { .. } => "old macOS",
            Fault::DoesNotBegin => "does not begin",
            Fault::Tool { tool } => tool,
        }
    }
}
