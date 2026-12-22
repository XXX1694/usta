use std::io;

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

pub(crate) const SILENT: &str = "no output";
const NOT_TYPED: &str = "the text could not be typed";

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
