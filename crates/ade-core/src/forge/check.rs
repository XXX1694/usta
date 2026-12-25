use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobId {
    pub run: u64,
    pub job: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Waits,
    Runs,
    Passed,
    Failed,
    Cancelled,
    Skipped,
    NeedsAPerson,
    NotRun,
    Unknown(String),
}

impl Outcome {
    pub fn is_going(&self) -> bool {
        matches!(self, Outcome::Waits | Outcome::Runs)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    #[serde(default)]
    pub group: String,
    pub outcome: Outcome,
    #[serde(default)]
    pub job: Option<JobId>,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub failed_step: Option<String>,
    #[serde(default)]
    pub began_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ended_at: Option<DateTime<Utc>>,
}

impl Check {
    pub fn took(&self) -> Option<TimeDelta> {
        let took = self.ended_at? - self.began_at?;
        (took >= TimeDelta::zero()).then_some(took)
    }

    pub fn is_the_same_as(&self, other: &Self) -> bool {
        self.name == other.name && self.group == other.group
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub going: usize,
    pub passed: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub skipped: usize,
    pub others: usize,
}

impl Tally {
    pub fn of(checks: &[Check]) -> Self {
        let mut tally = Self::default();
        for check in checks {
            let counted = match check.outcome {
                Outcome::Waits | Outcome::Runs => &mut tally.going,
                Outcome::Passed => &mut tally.passed,
                Outcome::Failed => &mut tally.failed,
                Outcome::Cancelled => &mut tally.cancelled,
                Outcome::Skipped => &mut tally.skipped,
                Outcome::NeedsAPerson | Outcome::NotRun | Outcome::Unknown(_) => &mut tally.others,
            };
            *counted += 1;
        }
        tally
    }

    pub fn done(&self) -> usize {
        self.passed + self.failed + self.cancelled + self.others
    }

    pub fn all(&self) -> usize {
        self.done() + self.going
    }
}
