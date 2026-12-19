use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::Path;

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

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

pub fn commit(root: &Path, message: &str) -> Result<String, GitError> {
    if message.trim().is_empty() {
        return Err(GitError::EmptyMessage);
    }
    let root = repo::worktree(root)?;
    let git = Git::at(&root);
    if !has_staged_changes(&git)? {
        git.run(&["add", "-A"])?;
        if !has_staged_changes(&git)? {
            return Err(GitError::NothingToCommit);
        }
    }
    let message = format!("--message={message}");
    git.run(&["commit", "--quiet", &message])?;
    short_head(&git)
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

fn has_staged_changes(git: &Git<'_>) -> Result<bool, GitError> {
    Ok(!git.succeeds(&["diff", "--no-ext-diff", "--cached", "--quiet"])?)
}
