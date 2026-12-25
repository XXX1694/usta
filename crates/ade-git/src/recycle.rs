use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

use crate::backup;
use crate::error::GitError;
use crate::foresight::names_in;
use crate::hidden::ignored_where_it_comes;
use crate::limit::Limit;
use crate::only_here::Sieve;
use crate::pool::{Ground, Pool, hides_edits};
use crate::private::is_private;
use crate::repo;
use crate::revert::PATCH_FORMAT;
use crate::run::{Git, args};
use crate::snapshot;

const GITIGNORE: &str = ".gitignore";
const FETCH_LIMIT: Duration = Duration::from_secs(30);

pub(crate) fn recycle(
    pool: &Pool,
    index: u8,
    path: &Path,
    ground: &Ground<'_>,
) -> Result<(), GitError> {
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
    pool.takes_its_own_away(index, path)?;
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

pub(crate) fn would_lose(
    repo: &gix::Repository,
    path: &Path,
    ground: &Ground<'_>,
    sieve: &Sieve<'_>,
) -> Result<bool, GitError> {
    if hides_edits(path)? {
        return Ok(true);
    }
    let comes = match !ground.is_new && has_own_commits(repo, ground.branch, ground.start)? {
        true => ground.branch,
        false => ground.start,
    };
    let is_in_the_way = ignored_where_it_comes(path, comes)?
        .iter()
        .any(|file| sieve.keeps(Path::new(file)));
    let loose = loose_files(path)?;
    let is_a_secret = |file: &String| is_private(file) && !sieve.brought_it_so(Path::new(file));
    if is_in_the_way || loose.iter().any(is_a_secret) {
        return Ok(true);
    }
    let hides_more = |file: &String| Path::new(file).file_name() == Some(OsStr::new(GITIGNORE));
    Ok(loose.iter().any(hides_more) && sieve.finds_any()?)
}

pub(crate) fn loose_files(slot: &Path) -> Result<Vec<String>, GitError> {
    let new = ["ls-files", "--others", "--exclude-standard", "-z"];
    Ok(names_in(&Git::at(slot).run(&new)?))
}

fn has_own_commits(repo: &gix::Repository, branch: &str, base: &str) -> Result<bool, GitError> {
    let name = format!("refs/heads/{branch}");
    let Some(mut reference) = repo.try_find_reference(name.as_str())? else {
        return Ok(false);
    };
    let tip = reference.peel_to_id()?.detach();
    Ok(snapshot::ahead_between(repo, tip, base)? > 0)
}
