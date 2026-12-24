use std::path::Path;
use std::time::Duration;

use crate::backup;
use crate::error::GitError;
use crate::limit::Limit;
use crate::pool::{Ground, Pool};
use crate::repo;
use crate::revert::PATCH_FORMAT;
use crate::run::{Git, args};
use crate::snapshot;

const FETCH_LIMIT: Duration = Duration::from_secs(30);

pub(crate) fn recycle(pool: &Pool, path: &Path, ground: &Ground<'_>) -> Result<(), GitError> {
    let Ground {
        branch,
        start,
        is_new,
    } = *ground;
    let repo = pool
        .linked(path)
        .ok_or_else(|| GitError::OutsidePool(path.to_path_buf()))?;
    let main = Git::at(&pool.repo);
    if !main.text(&["remote"])?.is_empty() {
        let _ = main.finishes_within(&["fetch", "--quiet"], &Limit::of(FETCH_LIMIT));
    }
    let slot = Git::at(path);
    if !snapshot::statuses(&repo)?.is_empty() {
        slot.run(&["add", "-A"])?;
        let leftovers = slot.run(&args(&[&["diff", "--cached"], &PATCH_FORMAT, &["HEAD"]]))?;
        backup::write(&repo::git_dir(&repo)?, &leftovers)?;
    }
    slot.run(&["reset", "--hard", "--quiet"])?;
    slot.run(&["clean", "-fd", "--quiet"])?;
    if is_new {
        slot.run(&["switch", "--quiet", "-c", branch, start])?;
    } else if has_own_commits(&repo, branch, start)? {
        slot.run(&["switch", "--quiet", branch])?;
    } else {
        slot.run(&["switch", "--quiet", "-C", branch, start])?;
    }
    Ok(())
}

fn has_own_commits(repo: &gix::Repository, branch: &str, base: &str) -> Result<bool, GitError> {
    let name = format!("refs/heads/{branch}");
    let Some(mut reference) = repo.try_find_reference(name.as_str())? else {
        return Ok(false);
    };
    let tip = reference.peel_to_id()?.detach();
    Ok(snapshot::ahead_between(repo, tip, base)? > 0)
}
