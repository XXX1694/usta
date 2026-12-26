use std::path::Path;

use chrono::{DateTime, Utc};

use crate::error::GitError;
use crate::history::CommitId;
use crate::run::Git;

const FORMAT: &str = "--format=%H%x1f%ct%x1f%s";
const FIELD: char = '\u{1f}';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub hash: String,
    pub at: DateTime<Utc>,
    pub subject: String,
}

fn read(line: &str) -> Option<Named> {
    let mut parts = line.splitn(3, FIELD);
    Some(Named {
        hash: parts.next()?.to_owned(),
        at: DateTime::from_timestamp(parts.next()?.parse().ok()?, 0)?,
        subject: parts.next()?.to_owned(),
    })
}

pub fn commits_named(root: &Path, ids: &[CommitId]) -> Result<Vec<Named>, GitError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let asks = ["log", "--no-walk=unsorted", "--ignore-missing", FORMAT];
    let hashes: Vec<String> = ids.iter().map(CommitId::to_string).collect();
    let hashes = hashes.iter().map(String::as_str);
    let asks: Vec<&str> = asks.into_iter().chain(hashes).chain(["--"]).collect();
    let told = Git::at(root).run(&asks)?;
    let told = String::from_utf8_lossy(&told);
    Ok(told.lines().filter_map(read).collect())
}
