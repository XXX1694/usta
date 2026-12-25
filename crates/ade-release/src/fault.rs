use std::path::PathBuf;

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
    #[error("the file is not the one that was published")]
    Damaged,
    #[error("{} needs {needs} bytes of free space", folder.display())]
    NoRoom { needs: u64, folder: PathBuf },
    #[error("{} cannot be written", folder.display())]
    NoRights { folder: PathBuf },
    #[error("Usta does not run from a place where it can be replaced")]
    Elsewhere(Elsewhere),
    #[error("the signature is not Usta's")]
    WrongSignature,
    #[error("the image holds another version than it was published for")]
    AnotherVersion,
    #[error("macOS {needs} is needed")]
    OldMacos { needs: String },
    #[error("{tool} failed")]
    Tool { tool: &'static str },
}

impl Fault {
    pub fn kind(&self) -> &'static str {
        match self {
            Fault::Cancelled => "cancelled",
            Fault::Stopped { .. } => "stopped",
            Fault::Damaged => "damaged",
            Fault::NoRoom { .. } => "no room",
            Fault::NoRights { .. } => "no rights",
            Fault::Elsewhere(Elsewhere::NoApp) => "no app",
            Fault::Elsewhere(Elsewhere::Image) => "runs from an image",
            Fault::Elsewhere(Elsewhere::Moved) => "moved by macOS",
            Fault::WrongSignature => "wrong signature",
            Fault::AnotherVersion => "another version",
            Fault::OldMacos { .. } => "old macOS",
            Fault::Tool { tool } => tool,
        }
    }
}
