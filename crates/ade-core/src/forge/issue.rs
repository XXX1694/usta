use chrono::{DateTime, Utc};

use super::talk::Author;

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
