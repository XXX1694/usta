use std::path::Path;

use crate::error::GitError;
use crate::repo;
use crate::run::Git;

pub fn ignored_directories(root: &Path) -> Result<Vec<String>, GitError> {
    let root = repo::worktree(root)?;
    let mut names: Vec<String> = directories(&root)?
        .into_iter()
        .filter(|name| !name.contains('/') && root.join(name).is_dir())
        .collect();
    names.sort();
    Ok(names)
}

pub(crate) fn directories(root: &Path) -> Result<Vec<String>, GitError> {
    let listing = Git::at(root).run(&[
        "ls-files",
        "--others",
        "--ignored",
        "--exclude-standard",
        "--directory",
        "-z",
    ])?;
    Ok(listing
        .split(|byte| *byte == 0)
        .filter_map(|entry| entry.strip_suffix(b"/"))
        .map(|entry| String::from_utf8_lossy(entry).into_owned())
        .collect())
}
