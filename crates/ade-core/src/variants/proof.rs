use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::Touched;
use crate::queue::{QueueReason, QueueStep};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub files: u32,
    pub added: u32,
    pub removed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantCheck {
    pub name: String,
    pub passed: bool,
    #[serde(default)]
    pub how: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", content = "of", rename_all = "snake_case")]
pub enum VariantChecks {
    #[default]
    NotYet,
    NoneChosen,
    NoneApproved,
    Ran(Vec<VariantCheck>),
    FolderGone,
}

impl VariantChecks {
    pub fn passed(&self) -> bool {
        matches!(self, Self::Ran(all) if !all.is_empty() && all.iter().all(|check| check.passed))
    }

    pub fn fell(&self) -> Option<&VariantCheck> {
        match self {
            Self::Ran(all) => all.iter().find(|check| !check.passed),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", content = "of", rename_all = "snake_case")]
pub enum NoPicture {
    ServerDidNotStart(String),
    AsksToSignIn,
    NoDevCommand,
    ScreensDidNotChange,
    SnapInPreview,
    NoBrowser,
    PageDidNotOpen(String),
    FolderGone,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", content = "of", rename_all = "snake_case")]
pub enum VariantPicture {
    #[default]
    NotYet,
    Taken {
        file: String,
        at: DateTime<Utc>,
    },
    Missing(NoPicture),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VariantProof {
    #[serde(default)]
    pub ended: Option<QueueStep>,
    #[serde(default)]
    pub reason: Option<QueueReason>,
    #[serde(default)]
    pub said: Option<String>,
    #[serde(default)]
    pub checks: VariantChecks,
    #[serde(default)]
    pub size: Option<Size>,
    #[serde(default)]
    pub touched: Touched,
    #[serde(default)]
    pub picture: VariantPicture,
    #[serde(default)]
    pub dollars: Option<f64>,
}

const MOST_WORDS_OF_THE_AGENT: usize = 240;

pub fn first_words(said: &str) -> Option<String> {
    let line = said.lines().map(str::trim).find(|line| !line.is_empty())?;
    let ends = |(at, sign): (usize, char)| {
        let rest = &line[at + sign.len_utf8()..];
        let is_over = rest.is_empty() || rest.starts_with(char::is_whitespace);
        (matches!(sign, '.' | '!' | '?' | '…') && is_over).then_some(at + sign.len_utf8())
    };
    let end = line.char_indices().find_map(ends).unwrap_or(line.len());
    let phrase = &line[..end];
    if phrase.chars().count() <= MOST_WORDS_OF_THE_AGENT {
        return Some(phrase.to_owned());
    }
    let kept: String = phrase.chars().take(MOST_WORDS_OF_THE_AGENT).collect();
    Some(format!("{}…", kept.trim_end()))
}
