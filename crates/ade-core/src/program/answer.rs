use std::io;

use thiserror::Error;

pub const SILENT: &str = "no output";
const LINES_TOLD: usize = 4;

#[derive(Debug, Error)]
pub enum ProgramError {
    #[error("{program} failed: {detail}")]
    Failed { program: String, detail: String },
    #[error("{0} did not answer in time")]
    TimedOut(String),
    #[error("{0} was given up")]
    GivenUp(String),
    #[error("{0} said more than Usta listens to")]
    TooMuch(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl ProgramError {
    pub fn in_short(&self) -> String {
        match self {
            ProgramError::Failed { program, .. } => format!("{program} failed"),
            other => other.to_string(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub code: Option<i32>,
    pub printed: Vec<u8>,
    pub complained: Vec<u8>,
    pub is_cut: bool,
}

impl Answer {
    pub fn is_good(&self) -> bool {
        self.code == Some(0) && !self.is_cut
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.printed).into_owned()
    }

    pub fn complaint(&self) -> String {
        let said = if self.complained.is_empty() {
            &self.printed
        } else {
            &self.complained
        };
        String::from_utf8_lossy(said).into_owned()
    }
}

pub(super) fn last_lines(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let from = lines.len().saturating_sub(LINES_TOLD);
    let kept = lines[from..].join(" / ");
    if kept.is_empty() {
        SILENT.to_owned()
    } else {
        kept
    }
}
