use std::path::Path;
use std::process::Output;
use std::time::Duration;

use crate::error::GitError;
use crate::halfway::halfway;
use crate::repo;
use crate::run::{Git, args, failure};

pub(crate) const LIMIT: Duration = Duration::from_secs(10 * 60);
const BEGAN_AND_CONFLICTS: i32 = 1;
const BEGAN_AND_UNSIGNED: &str = "failed to write commit object";

pub(crate) enum Joined {
    Whole,
    Conflicts(Vec<String>),
}

pub(crate) fn join(
    root: &Path,
    options: &[&str],
    theirs: &str,
    limit: Duration,
) -> Result<Joined, GitError> {
    if let Some(begun) = halfway(&repo::open(root)?) {
        return Err(GitError::Unfinished(begun));
    }
    let git = Git::at(root);
    let nothing_is_staged = git.succeeds(&["diff", "--cached", "--quiet"])?;
    let merge = args(&[&["merge", "--no-edit", "--quiet"], options, &[theirs]]);
    let output = match git.output_within(&merge, limit) {
        Err(GitError::TimedOut(_)) => {
            return after_the_limit(&git, theirs, nothing_is_staged, limit);
        }
        other => other?,
    };
    if output.status.success() {
        return Ok(Joined::Whole);
    }
    if !began(&output) {
        return Err(failure(&merge, &output));
    }
    let conflicts = conflicts_of(&git)?;
    if is_merging(&git)? {
        git.run(&["merge", "--abort"])?;
    }
    if conflicts.is_empty() {
        Err(failure(&merge, &output))
    } else {
        Ok(Joined::Conflicts(conflicts))
    }
}

fn began(output: &Output) -> bool {
    let said = String::from_utf8_lossy(&output.stderr);
    output.status.code() == Some(BEGAN_AND_CONFLICTS) || said.contains(BEGAN_AND_UNSIGNED)
}

fn after_the_limit(
    git: &Git<'_>,
    theirs: &str,
    nothing_was_staged: bool,
    limit: Duration,
) -> Result<Joined, GitError> {
    if git.succeeds(&["merge-base", "--is-ancestor", theirs, "HEAD"])? {
        return Ok(Joined::Whole);
    }
    if is_merging(git)? {
        git.run(&["merge", "--abort"])?;
    } else if nothing_was_staged {
        git.run(&["reset", "--quiet", "--merge", "HEAD"])?;
    }
    Err(GitError::MergeStopped(limit))
}

fn conflicts_of(git: &Git<'_>) -> Result<Vec<String>, GitError> {
    let listing = git.run(&["diff", "--name-only", "--diff-filter=U", "-z"])?;
    Ok(listing
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect())
}

fn is_merging(git: &Git<'_>) -> Result<bool, GitError> {
    git.succeeds(&["rev-parse", "--quiet", "--verify", "MERGE_HEAD"])
}
