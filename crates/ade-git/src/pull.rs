use std::path::Path;
use std::time::Duration;

use crate::error::GitError;
use crate::halfway::halfway;
use crate::join::{Joined, LIMIT, join};
use crate::limit::Limit;
use crate::remote::origin;
use crate::repo;
use crate::run::Git;
use crate::undo::gives_back_a_mark;

const FETCH_LIMIT: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brought {
    Nothing,
    Commits(u32),
    Conflicts(Vec<String>),
}

pub fn bring_in(root: &Path) -> Result<Brought, GitError> {
    bring(root, Kin::Known, &Limit::of(LIMIT))
}

pub fn bring_in_within(root: &Path, limit: &Limit) -> Result<Brought, GitError> {
    bring(root, Kin::Known, limit)
}

pub fn bring_in_a_stranger(root: &Path) -> Result<Brought, GitError> {
    bring(root, Kin::Stranger, &Limit::of(LIMIT))
}

pub fn fetch_own_branch(root: &Path) -> Result<(), GitError> {
    let repo = repo::open(root)?;
    let branch = repo::branch(&repo)?.ok_or(GitError::Detached)?;
    let refspec = format!("+refs/heads/{branch}:refs/remotes/origin/{branch}");
    Git::at(&repo::root(&repo)?).runs_within(
        &["fetch", "--quiet", "origin", &refspec],
        &Limit::of(FETCH_LIMIT),
    )
}

pub fn bring_in_the_base(root: &Path, base: &str) -> Result<Brought, GitError> {
    bring_from(root, Some(base), Kin::Known, &Limit::of(LIMIT))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kin {
    Known,
    Stranger,
}

fn bring(root: &Path, kin: Kin, limit: &Limit) -> Result<Brought, GitError> {
    bring_from(root, None, kin, limit)
}

fn bring_from(
    root: &Path,
    other: Option<&str>,
    kin: Kin,
    limit: &Limit,
) -> Result<Brought, GitError> {
    let repo = repo::open(root)?;
    gives_back_a_mark(&repo)?;
    if let Some(begun) = halfway(&repo) {
        return Err(GitError::Unfinished(begun));
    }
    let branch = repo::branch(&repo)?.ok_or(GitError::Detached)?;
    if origin(&repo).is_none() {
        return Err(GitError::NoRemote);
    }
    let root = repo::root(&repo)?;
    let git = Git::at(&root);
    let branch = other.unwrap_or(&branch);
    let theirs = format!("refs/remotes/origin/{branch}");
    let refspec = format!("+refs/heads/{branch}:{theirs}");
    git.runs_within(
        &["fetch", "--quiet", "origin", &refspec],
        &Limit::of(FETCH_LIMIT),
    )?;
    let missing = git.text(&["rev-list", "--count", &format!("HEAD..{theirs}")])?;
    let missing: u32 = missing.parse().unwrap_or_default();
    if missing == 0 {
        return Ok(Brought::Nothing);
    }
    let is_kin = git.succeeds(&["merge-base", "HEAD", &theirs])?;
    if !is_kin && kin == Kin::Known {
        return Err(GitError::Strangers(top_level(&git, &theirs)?));
    }
    let options: &[&str] = match is_kin {
        true => &["--ff"],
        false => &["--allow-unrelated-histories"],
    };
    Ok(match join(&root, options, &theirs, limit)? {
        Joined::Whole => Brought::Commits(missing),
        Joined::Conflicts(files) => Brought::Conflicts(files),
    })
}

fn top_level(git: &Git<'_>, theirs: &str) -> Result<Vec<String>, GitError> {
    let listing = git.run(&["ls-tree", "--name-only", "-z", theirs])?;
    Ok(listing
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect())
}
