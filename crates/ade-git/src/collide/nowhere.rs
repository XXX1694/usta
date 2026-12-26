use std::path::Path;

use super::room::Room;
use crate::error::GitError;
use crate::repo;
use crate::run::Git;

const ITS_TREE: &str = "^{tree}";
const HERE_AND_THERE: [&str; 2] = ["refs/heads", "refs/remotes/origin"];

pub fn commits_sent_nowhere(root: &Path, base: &str) -> Result<usize, GitError> {
    let repo = repo::open(root)?;
    let [ours, theirs] = HERE_AND_THERE.map(|side| format!("{side}/{base}"));
    let (Some(here), Some(there)) = (tip(&repo, &ours)?, tip(&repo, &theirs)?) else {
        return Ok(0);
    };
    if here == there {
        return Ok(0);
    }
    let asks = [
        "rev-list",
        "--count",
        "--no-merges",
        &ours,
        "--not",
        "--remotes",
    ];
    let count = Git::at(root).text(&asks)?;
    let count = count.trim().parse().unwrap_or_default();
    let is_there = count > 0 && brings_nothing(&repo, root, [&ours, &theirs]).unwrap_or_default();
    Ok(if is_there { 0 } else { count })
}

fn tip(repo: &gix::Repository, name: &str) -> Result<Option<gix::ObjectId>, GitError> {
    let Some(mut reference) = repo.try_find_reference(name)? else {
        return Ok(None);
    };
    Ok(Some(reference.peel_to_id()?.detach()))
}

fn brings_nothing(
    repo: &gix::Repository,
    root: &Path,
    [ours, theirs]: [&str; 2],
) -> Result<bool, GitError> {
    let common = repo::common_dir(repo)?;
    let merged = Room::beside(root, &common)?.merged(ours, theirs)?;
    let there = [theirs, ITS_TREE].concat();
    let there = Git::at(root).text(&["rev-parse", &there])?;
    Ok(merged.clashes.is_empty() && merged.tree == there.trim())
}
