use std::path::Path;
use std::time::Duration;

use crate::error::GitError;
use crate::halfway::halfway;
use crate::join::{Joined, LIMIT, join};
use crate::remote::origin;
use crate::repo;
use crate::run::Git;

const FETCH_LIMIT: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brought {
    Nothing,
    Commits(u32),
    Conflicts(Vec<String>),
}

pub fn bring_in(root: &Path) -> Result<Brought, GitError> {
    bring_in_within(root, LIMIT)
}

pub fn bring_in_within(root: &Path, limit: Duration) -> Result<Brought, GitError> {
    let repo = repo::open(root)?;
    if let Some(begun) = halfway(&repo) {
        return Err(GitError::Unfinished(begun));
    }
    let branch = repo::branch(&repo)?.ok_or(GitError::Detached)?;
    if origin(&repo).is_none() {
        return Err(GitError::NoRemote);
    }
    let root = repo::root(&repo)?;
    let git = Git::at(&root);
    let theirs = format!("refs/remotes/origin/{branch}");
    let refspec = format!("+refs/heads/{branch}:{theirs}");
    git.runs_within(&["fetch", "--quiet", "origin", &refspec], FETCH_LIMIT)?;
    let missing = git.text(&["rev-list", "--count", &format!("HEAD..{theirs}")])?;
    let missing: u32 = missing.parse().unwrap_or_default();
    if missing == 0 {
        return Ok(Brought::Nothing);
    }
    Ok(match join(&root, &[], &theirs, limit)? {
        Joined::Whole => Brought::Commits(missing),
        Joined::Conflicts(files) => Brought::Conflicts(files),
    })
}
