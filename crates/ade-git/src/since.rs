use std::path::Path;

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

const NOTHING_COMMITTED: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const HEAD: &str = "HEAD";

pub fn stands_at(root: &Path) -> Option<String> {
    let repo = repo::open(root).ok()?;
    let head = repo.rev_parse_single(HEAD).ok();
    Some(head.map_or_else(|| NOTHING_COMMITTED.to_owned(), |head| head.to_string()))
}

pub fn paths_since(root: &Path, commit: &str) -> Result<Vec<String>, GitError> {
    let commit = repo::revision(commit)?;
    let repo = repo::open(root)?;
    let root = repo::root(&repo)?;
    let names = [
        "diff",
        "--name-only",
        "--no-renames",
        "-z",
        commit,
        HEAD,
        "--",
    ];
    let told = Git::at(&root).run(&names)?;
    let told = String::from_utf8_lossy(&told);
    let paths = told.split('\0').filter(|path| !path.is_empty());
    Ok(paths.map(ToOwned::to_owned).collect())
}
