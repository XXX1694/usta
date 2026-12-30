use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;
use std::time::Duration;

use crate::error::GitError;
use crate::limit::Limit;
use crate::repo;
use crate::run::Git;
use crate::seen::{Seen, commit_seen_within};
use crate::{diff, snapshot};

pub(crate) const COMMIT_LIMIT: Duration = Duration::from_secs(10 * 60);

pub fn stage(root: &Path, path: &str) -> Result<(), GitError> {
    let root = repo::worktree(root)?;
    Git::at(&root)
        .literal()
        .run(&["add", "-A", "--", repo::relative(path)?])?;
    Ok(())
}

pub fn unstage(root: &Path, path: &str) -> Result<(), GitError> {
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let git = Git::at(&root).literal();
    let path = repo::relative(path)?;
    if repo::is_unborn(&repo)? {
        git.run(&["rm", "--cached", "-r", "--quiet", "--", path])?;
    } else {
        git.run(&["restore", "--staged", "--", path])?;
    }
    Ok(())
}

pub fn commit_limit() -> Limit {
    Limit::of(COMMIT_LIMIT)
}

pub fn commit(root: &Path, message: &str) -> Result<String, GitError> {
    commit_within(root, message, &commit_limit())
}

pub fn commit_within(root: &Path, message: &str, limit: &Limit) -> Result<String, GitError> {
    let files = diff::changes(root)?;
    let statuses = snapshot::statuses(&repo::open(root)?)?;
    let seen = Seen {
        files: &files,
        statuses: &statuses,
    };
    Ok(commit_seen_within(root, message, seen, limit)?.commit)
}

pub(crate) fn make(git: &Git<'_>, message: &str, limit: &Limit) -> Result<String, GitError> {
    let message = format!("--message={message}");
    let before = tip(git)?;
    match git.runs_within(&["commit", "--quiet", &message], limit) {
        Ok(()) => {}
        Err(GitError::TimedOut(_)) if tip(git)? != before => {}
        Err(GitError::TimedOut(_)) => return Err(GitError::CommitStopped(limit.length())),
        Err(GitError::Command { stderr, .. }) => {
            return Err(GitError::Command {
                args: vec!["commit".to_owned()],
                stderr,
            });
        }
        Err(other) => return Err(other),
    }
    short_head(git)
}

fn tip(git: &Git<'_>) -> Result<Option<Vec<u8>>, GitError> {
    let output = git.output(&["rev-parse", "--verify", "--quiet", "HEAD"])?;
    Ok(output.status.success().then_some(output.stdout))
}

pub fn exclude(root: &Path, pattern: &str) -> Result<bool, GitError> {
    let pattern = pattern.trim();
    if pattern.is_empty() || pattern.contains(['\n', '\0']) {
        return Err(GitError::InvalidPath(pattern.to_owned()));
    }
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    if Git::at(&root).succeeds(&["check-ignore", "--quiet", "--", pattern])? {
        return Ok(false);
    }
    let folder = repo::common_dir(&repo)?.join("info");
    let file = folder.join("exclude");
    let existing = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    if existing.lines().any(|line| line.trim() == pattern) {
        return Ok(false);
    }
    fs::create_dir_all(&folder)?;
    let gap = if existing.is_empty() || existing.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    let mut handle = OpenOptions::new().append(true).create(true).open(&file)?;
    handle.write_all(format!("{gap}{pattern}\n").as_bytes())?;
    Ok(true)
}

pub(crate) fn short_head(git: &Git<'_>) -> Result<String, GitError> {
    git.text(&["rev-parse", "--short=7", "HEAD"])
}

pub(crate) fn has_staged_changes(git: &Git<'_>) -> Result<bool, GitError> {
    Ok(!git.succeeds(&["diff", "--no-ext-diff", "--cached", "--quiet"])?)
}
