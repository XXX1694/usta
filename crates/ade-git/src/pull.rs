use std::path::Path;
use std::time::Duration;

use crate::error::GitError;
use crate::merge::{abandon, conflicts_of};
use crate::remote::origin;
use crate::repo;
use crate::run::{Git, failure};

const FETCH_LIMIT: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brought {
    Nothing,
    Commits(u32),
    Conflicts(Vec<String>),
}

pub fn bring_in(root: &Path) -> Result<Brought, GitError> {
    let repo = repo::open(root)?;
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
    let merge = ["merge", "--no-edit", "--quiet", theirs.as_str()];
    let output = git.output(&merge)?;
    if output.status.success() {
        return Ok(Brought::Commits(missing));
    }
    let conflicts = conflicts_of(&git)?;
    abandon(&git)?;
    if conflicts.is_empty() {
        Err(failure(&merge, &output))
    } else {
        Ok(Brought::Conflicts(conflicts))
    }
}
