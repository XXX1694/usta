use std::path::Path;

use super::room::Room;
use crate::error::GitError;
use crate::repo;
use crate::run::Git;

const HERE_AND_THERE: [&str; 2] = ["refs/heads", "refs/remotes/origin"];

pub fn commits_sent_nowhere(root: &Path, base: &str) -> Result<usize, GitError> {
    let git = Git::at(root);
    let [ours, theirs] = HERE_AND_THERE.map(|side| format!("{side}/{base}"));
    for side in [&ours, &theirs] {
        if !git.succeeds(&["rev-parse", "--quiet", "--verify", side])? {
            return Ok(0);
        }
    }
    let asks = [
        "rev-list",
        "--count",
        "--no-merges",
        &ours,
        "--not",
        "--remotes",
    ];
    let count = git.text(&asks)?.trim().parse().unwrap_or_default();
    let is_there = count > 0 && bring_nothing(root, &ours, &theirs).unwrap_or_default();
    Ok(if is_there { 0 } else { count })
}

fn bring_nothing(root: &Path, ours: &str, theirs: &str) -> Result<bool, GitError> {
    let common = repo::common_dir(&repo::open(root)?)?;
    let merged = Room::beside(root, &common)?.merged(ours, theirs)?;
    let there = format!("{theirs}^{{tree}}");
    let there = Git::at(root).text(&["rev-parse", &there])?;
    Ok(merged.clashes.is_empty() && merged.tree == there.trim())
}
