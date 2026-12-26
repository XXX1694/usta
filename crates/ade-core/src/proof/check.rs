use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{ran, short};
use crate::wish::{self, Act};

const NOT_RUN_AGAIN: &str = "not run again, no file changed since it passed";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ended {
    Passed,
    Failed,
    NotStarted(String),
    TooLong(u64),
    LeftOut,
    Stopped,
    NoTests,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenCheck {
    pub name: String,
    pub command: String,
    pub passed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Ended>,
    pub at: DateTime<Utc>,
    #[serde(default)]
    pub started_at: DateTime<Utc>,
    #[serde(default)]
    pub is_outdated: bool,
    #[serde(default)]
    pub is_from_earlier: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suites: Vec<String>,
    #[serde(default)]
    pub is_part: bool,
}

impl ProvenCheck {
    pub fn not_run_again(name: &str) -> String {
        format!("{name}: {NOT_RUN_AGAIN}")
    }

    pub(super) fn may_write(&self) -> bool {
        let wished = wish::of(&self.command);
        let acts = wished.acts();
        let formats = !acts.is_empty() && acts.iter().all(|act| matches!(act, Act::Format));
        formats || ran::rewrites(&self.command)
    }

    pub(super) fn holds(&self) -> bool {
        self.passed && !self.is_outdated
    }

    pub(super) fn is_failed(&self) -> bool {
        !self.passed && matches!(self.ended, None | Some(Ended::Failed | Ended::Passed))
    }

    pub(super) fn is_cut_short(&self) -> bool {
        !self.passed && !self.is_failed()
    }

    pub(super) fn is_of_the_project(&self) -> bool {
        !self.name.is_empty()
    }

    pub(super) fn is_only_a_part(&self) -> bool {
        self.is_part && !self.is_of_the_project()
    }

    fn trouble_of_a_run(&self) -> String {
        let run = short(&self.command);
        match &self.ended {
            Some(Ended::NotStarted(why)) => format!("`{run}` did not start: {why}"),
            Some(Ended::NoTests) => format!("`{run}` ran no tests"),
            _ => format!("`{run}` failed"),
        }
    }

    pub(super) fn trouble(&self) -> String {
        if !self.is_of_the_project() {
            return self.trouble_of_a_run();
        }
        match &self.ended {
            Some(Ended::NoTests) => format!("The check {} ran no tests", self.name),
            Some(Ended::NotStarted(why)) => format!("The check {} did not start: {why}", self.name),
            Some(Ended::TooLong(_)) => format!("The check {} ran out of time", self.name),
            Some(Ended::LeftOut) => format!("The check {} had no time left", self.name),
            Some(Ended::Stopped) => format!("The check {} was stopped", self.name),
            _ => format!("The check {} fails", self.name),
        }
    }

    pub(super) fn verdict(&self) -> String {
        if self.is_cut_short() {
            return match &self.ended {
                Some(Ended::NotStarted(_)) => "did not start".to_owned(),
                Some(Ended::TooLong(_)) => "ran out of time".to_owned(),
                Some(Ended::NoTests) => "ran no tests".to_owned(),
                _ => "was not run to the end".to_owned(),
            };
        }
        let when = match (self.passed, self.is_from_earlier, self.is_outdated) {
            (true, true, _) => " earlier, not run again",
            (true, false, true) => ", and something changed after it",
            _ => "",
        };
        format!("{}{when}", verdict(self.passed))
    }
}

pub(super) fn verdict(passed: bool) -> &'static str {
    if passed { "passed" } else { "failed" }
}
