use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::check::{Check, Outcome, Tally};
use super::repo::PrId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrState {
    Open,
    Queued,
    Merged,
    Closed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Joins {
    Yes,
    Conflicts,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gate {
    Open,
    OpenWithFailures,
    Blocked,
    Behind,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Review {
    #[default]
    NotNeeded,
    Awaited,
    Approved,
    ChangesRequested,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commit {
    pub sha: String,
    pub title: String,
    pub author: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pr {
    pub id: PrId,
    pub url: String,
    pub title: String,
    pub state: PrState,
    pub is_draft: bool,
    pub head: String,
    pub branch: String,
    pub base: String,
    pub from_a_fork: bool,
    pub joins: Joins,
    pub gate: Gate,
    #[serde(default)]
    pub held_by: Option<String>,
    pub review: Review,
    #[serde(default)]
    pub asked_by: Vec<String>,
    pub checks: Vec<Check>,
    #[serde(default)]
    pub open_threads: u32,
    #[serde(default)]
    pub closes: Vec<u64>,
    #[serde(default)]
    pub merged_as: Option<String>,
    #[serde(default)]
    pub commits: Vec<Commit>,
    #[serde(default)]
    pub commit_count: usize,
    #[serde(default)]
    pub files: usize,
    #[serde(default)]
    pub added: usize,
    #[serde(default)]
    pub removed: usize,
    pub changed_at: DateTime<Utc>,
}

impl Pr {
    pub fn tally(&self) -> Tally {
        Tally::of(&self.checks)
    }

    pub fn is_over(&self) -> bool {
        matches!(self.state, PrState::Merged | PrState::Closed)
    }

    pub fn failed(&self) -> impl Iterator<Item = &Check> {
        let failed = |check: &&Check| check.outcome == Outcome::Failed;
        self.checks.iter().filter(failed)
    }

    pub fn is_going(&self) -> bool {
        self.checks.iter().any(|check| check.outcome.is_going())
    }
}
