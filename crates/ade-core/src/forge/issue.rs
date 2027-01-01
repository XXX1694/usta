use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::repo::{Kind, Repo};
use super::talk::Author;

const ISSUES: &str = "issues";
const ISSUES_ON_GITLAB: &str = "-/issues";
const PAGES: [&str; 2] = ["/-/issues/", "/issues/"];
const MOST_DIGITS: usize = 7;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub url: Option<String>,
    pub labels: Vec<String>,
    pub author: Author,
    pub is_open: bool,
    pub changed_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IssueId {
    pub repo: Repo,
    pub number: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IssueLink {
    pub id: IssueId,
    pub title: String,
    pub closed_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told_at: Option<DateTime<Utc>>,
}

impl IssueLink {
    pub fn asks_for_work(&self) -> String {
        format!("Work on issue {}", self.id.number)
    }
}

fn number(digits: &str) -> Option<u64> {
    let is_short = !digits.is_empty() && digits.len() <= MOST_DIGITS;
    let is_plain = digits.bytes().all(|digit| digit.is_ascii_digit());
    let number = digits
        .parse()
        .ok()
        .filter(|_| is_short && is_plain && !digits.starts_with('0'));
    number.filter(|number| *number > 0)
}

impl IssueId {
    pub fn named(text: &str, here: Option<&Repo>) -> Option<Self> {
        let text = text.trim();
        if text.contains(char::is_whitespace) {
            return None;
        }
        if let Some(number) = number(text.strip_prefix('#').unwrap_or(text)) {
            let repo = here?.clone();
            return Some(Self { repo, number });
        }
        let (home, rest) = PAGES.iter().find_map(|part| text.split_once(part))?;
        let repo = Repo::at(home).filter(|repo| repo.page() == home)?;
        let digits = rest.split(['/', '?', '#']).next()?;
        let number = number(digits)?;
        Some(Self { repo, number })
    }

    pub fn page(&self) -> String {
        let part = match self.repo.kind {
            Kind::GitHub => ISSUES,
            Kind::GitLab => ISSUES_ON_GITLAB,
        };
        format!("{}/{part}/{}", self.repo.page(), self.number)
    }
}

impl fmt::Display for IssueId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}#{}", self.repo, self.number)
    }
}
