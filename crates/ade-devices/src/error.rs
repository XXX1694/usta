use std::io;

use ade_core::ProgramError;
use ade_core::program::SILENT;

#[derive(Debug, thiserror::Error)]
pub enum DeviceError {
    #[error("{tool} is not installed. Install it with: {hint}")]
    Missing { tool: String, hint: String },
    #[error("{0}")]
    Refused(String),
    #[error("{program} failed: {detail}")]
    Failed { program: String, detail: String },
    #[error("{0} did not answer in time")]
    TimedOut(String),
    #[error(
        "there is no element {0} in the last snapshot, take a new one with get_accessibility_tree"
    )]
    NoSuchElement(String),
    #[error("the element {0} has no place on the screen")]
    NotOnScreen(String),
    #[error("the browser said: {0}")]
    Protocol(String),
    #[error("unreadable answer: {0}")]
    Parse(String),
    #[error("{0} is not supported on this device")]
    Unsupported(&'static str),
    #[error(transparent)]
    Io(#[from] io::Error),
}

const TOOLS_GONE: &str = "Its tools are no longer on this Mac.";
const SILENT_DEVICE: &str = "It does not answer. It may have been closed.";
const NOT_TYPED: &str = "the text could not be typed";

impl From<ProgramError> for DeviceError {
    fn from(error: ProgramError) -> Self {
        match error {
            ProgramError::Failed { program, detail } => Self::Failed { program, detail },
            ProgramError::TimedOut(program) => Self::TimedOut(program),
            ProgramError::Io(error) => Self::Io(error),
            other => Self::Refused(other.to_string()),
        }
    }
}

impl DeviceError {
    pub(crate) fn failed_silently(&self) -> bool {
        matches!(self, Self::Failed { detail, .. } if detail == SILENT)
    }

    pub(crate) fn without(self, typed: &str) -> Self {
        let typed = typed.trim();
        match self {
            Self::Failed { program, detail } if !typed.is_empty() && detail.contains(typed) => {
                Self::Failed {
                    program,
                    detail: NOT_TYPED.to_owned(),
                }
            }
            other => other,
        }
    }

    pub fn plainly(&self) -> &'static str {
        match self {
            Self::Missing { .. } => TOOLS_GONE,
            Self::Io(error) if error.kind() == io::ErrorKind::NotFound => TOOLS_GONE,
            _ => SILENT_DEVICE,
        }
    }

    pub fn missing(tool: &str, hint: &str) -> Self {
        Self::Missing {
            tool: tool.to_owned(),
            hint: hint.to_owned(),
        }
    }

    pub fn is_missing_tool(&self) -> bool {
        matches!(self, Self::Missing { .. })
    }
}
