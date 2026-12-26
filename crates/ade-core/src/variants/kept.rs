use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

pub const LIES_FOR: TimeDelta = TimeDelta::days(7);
pub const COMES_BACK_FOR: TimeDelta = TimeDelta::days(30);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub point: String,
    pub print: String,
    #[serde(default)]
    pub left_out: Vec<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub made_its_branch: bool,
    #[serde(default)]
    pub head: Option<String>,
    pub leaves_at: DateTime<Utc>,
}

impl Kept {
    pub fn comes_back_until(&self) -> DateTime<Utc> {
        self.leaves_at + COMES_BACK_FOR
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", content = "of", rename_all = "snake_case")]
pub enum WhyStays {
    Changed,
    NotSaved(String),
    OwnFiles(Vec<String>),
    LooseCommits,
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", content = "of", rename_all = "snake_case")]
pub enum Folder {
    #[default]
    Here,
    Stays(WhyStays),
    Gone(DateTime<Utc>),
    ComesBack(DateTime<Utc>),
    NotBack(DateTime<Utc>),
    WithThePerson,
}

impl Folder {
    pub fn is_gone(&self) -> bool {
        matches!(self, Self::Gone(_) | Self::ComesBack(_) | Self::NotBack(_))
    }
}
