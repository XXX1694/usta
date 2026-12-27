use std::path::Path;
use std::time::Duration;

use gix::Repository;

use crate::error::GitError;
use crate::halfway::halfway;
use crate::hidden;
use crate::join::{Joined, join};
use crate::limit::Limit;
use crate::remote::origin;
use crate::repo;
use crate::run::Git;

const FETCH_LIMIT: Duration = Duration::from_secs(60);
const STEP_LIMIT: Duration = Duration::from_secs(120);
const FORWARD: [&str; 4] = ["merge", "--quiet", "--ff-only", "--no-overwrite-ignore"];
const REFUSALS: [&str; 2] = ["would be overwritten", "would lose untracked files"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InTheWay {
    AnotherBranch(String),
    Unfinished,
    Loose(u32),
    OwnCommits(u32),
    OwnFiles(Vec<String>),
    OwnEdits(Vec<String>),
    BothChange(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TakenIn {
    Nothing,
    Commits(u32),
    Not(InTheWay),
}

fn theirs(base: &str) -> String {
    format!("refs/remotes/origin/{base}")
}

fn count(git: &Git<'_>, range: &str) -> Result<u32, GitError> {
    let told = git.text(&["rev-list", "--count", range])?;
    Ok(told.parse().unwrap_or_default())
}

fn missing(repo: &Repository, base: &str) -> Result<u32, GitError> {
    if origin(repo).is_none() {
        return Err(GitError::NoRemote);
    }
    let (root, theirs) = (repo::root(repo)?, theirs(base));
    let git = Git::at(&root);
    let refspec = format!("+refs/heads/{base}:{theirs}");
    git.runs_within(
        &["fetch", "--quiet", "origin", &refspec],
        &Limit::of(FETCH_LIMIT),
    )?;
    count(&git, &format!("HEAD..{theirs}"))
}

pub fn lags_behind(root: &Path, base: &str) -> Result<u32, GitError> {
    let repo = repo::open(root)?;
    match repo::branch(&repo)? {
        Some(branch) if branch == base => missing(&repo, base),
        _ => Ok(0),
    }
}

fn in_the_way(repo: &Repository, base: &str) -> Result<Option<InTheWay>, GitError> {
    let branch = repo::branch(repo)?.ok_or(GitError::Detached)?;
    if branch != base {
        return Ok(Some(InTheWay::AnotherBranch(branch)));
    }
    if halfway(repo).is_some() {
        return Ok(Some(InTheWay::Unfinished));
    }
    let root = repo::root(repo)?;
    let git = Git::at(&root);
    let loose = git.text(&["status", "--porcelain", "--untracked-files=no"])?;
    let loose = loose.lines().count();
    if loose > 0 {
        return Ok(Some(InTheWay::Loose(
            u32::try_from(loose).unwrap_or(u32::MAX),
        )));
    }
    let own = count(&git, &format!("{}..HEAD", theirs(base)))?;
    Ok((own > 0).then_some(InTheWay::OwnCommits(own)))
}

fn what_would_be_lost(root: &Path, comes: &str) -> Result<Option<InTheWay>, GitError> {
    match hidden::refuse_early(root, comes, true) {
        Ok(()) => Ok(None),
        Err(GitError::InTheWay(files)) => Ok(Some(InTheWay::OwnFiles(files))),
        Err(GitError::EditsInTheWay(files)) => Ok(Some(InTheWay::OwnEdits(files))),
        Err(error) => Err(error),
    }
}

fn is_a_refusal(error: &GitError) -> bool {
    let GitError::Command { stderr, .. } = error else {
        return false;
    };
    REFUSALS.iter().any(|sign| stderr.contains(sign))
}

fn steps_forward(root: &Path, comes: &str, commits: u32) -> Result<TakenIn, GitError> {
    let merge = [&FORWARD[..], &[comes]].concat();
    match Git::at(root).runs_within(&merge, &Limit::of(STEP_LIMIT)) {
        Ok(()) => Ok(TakenIn::Commits(commits)),
        Err(error) if is_a_refusal(&error) => what_would_be_lost(root, comes)?
            .map(TakenIn::Not)
            .ok_or(error),
        Err(error) => Err(error),
    }
}

pub fn take_in(root: &Path, base: &str) -> Result<TakenIn, GitError> {
    let repo = repo::open(root)?;
    let missing = missing(&repo, base)?;
    if let Some(stands) = in_the_way(&repo, base)? {
        return Ok(TakenIn::Not(stands));
    }
    if missing == 0 {
        return Ok(TakenIn::Nothing);
    }
    let (root, comes) = (repo::root(&repo)?, theirs(base));
    match what_would_be_lost(&root, &comes)? {
        Some(stands) => Ok(TakenIn::Not(stands)),
        None => steps_forward(&root, &comes, missing),
    }
}

pub fn join_in(root: &Path, base: &str) -> Result<TakenIn, GitError> {
    let repo = repo::open(root)?;
    let missing = missing(&repo, base)?;
    match in_the_way(&repo, base)? {
        Some(InTheWay::OwnCommits(_)) | None => {}
        Some(stands) => return Ok(TakenIn::Not(stands)),
    }
    if missing == 0 {
        return Ok(TakenIn::Nothing);
    }
    let (root, comes) = (repo::root(&repo)?, theirs(base));
    let stands = match join(&root, &[], &comes, &Limit::of(STEP_LIMIT)) {
        Ok(Joined::Whole) => return Ok(TakenIn::Commits(missing)),
        Ok(Joined::Conflicts(files)) => InTheWay::BothChange(files),
        Err(GitError::InTheWay(files)) => InTheWay::OwnFiles(files),
        Err(GitError::EditsInTheWay(files)) => InTheWay::OwnEdits(files),
        Err(error) => return Err(error),
    };
    Ok(TakenIn::Not(stands))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::run::isolate;

    #[test]
    fn a_file_that_comes_after_the_look_is_not_replaced() {
        isolate();
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let (git, own) = (Git::at(root), root.join(".env"));
        let does = |args: &[&str]| git.run(args).unwrap();
        does(&["init", "--quiet"]);
        fs::write(root.join(".gitignore"), ".env\n").unwrap();
        does(&["add", "-A"]);
        does(&["commit", "--quiet", "-m", "one"]);
        does(&["switch", "--quiet", "-c", "side"]);
        fs::write(&own, "TEMPLATE\n").unwrap();
        does(&["add", "--force", ".env"]);
        does(&["commit", "--quiet", "-m", "two"]);
        does(&["switch", "--quiet", "main"]);

        fs::write(&own, "MY_SECRET=1\n").unwrap();
        let taken = steps_forward(root, "side", 1);
        assert_eq!(fs::read_to_string(&own).unwrap(), "MY_SECRET=1\n");
        let stands = InTheWay::OwnFiles(vec![".env".to_owned()]);
        assert_eq!(taken.unwrap(), TakenIn::Not(stands));
    }
}
