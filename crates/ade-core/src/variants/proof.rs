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
    BaseNotKnown,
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
    BaseNotKnown,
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
    #[serde(default)]
    pub looked_at: Option<DateTime<Utc>>,
}

impl VariantProof {
    pub fn is_of_an_earlier_turn(&self, turn_began: Option<DateTime<Utc>>) -> bool {
        let known = self.looked_at.zip(turn_began);
        known.is_some_and(|(looked_at, began)| began > looked_at)
    }

    pub fn begins_anew(&mut self) {
        *self = Self {
            ended: self.ended,
            reason: self.reason.take(),
            dollars: self.dollars,
            ..Self::default()
        };
    }
}

const MOST_WORDS_OF_THE_AGENT: usize = 240;

pub fn first_words(said: &str) -> Option<String> {
    let is_a_mark = |sign: char| sign.is_whitespace() || "#*_>`".contains(sign);
    let lines = said.lines().map(str::trim_end);
    let mut lines = lines.map(|line| line.trim_start_matches(is_a_mark));
    let line = lines.find(|line| !line.is_empty())?;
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
