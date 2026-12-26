use std::collections::HashSet;
use std::path::Path;

use crate::error::GitError;
use crate::run::Git;

const KNOWN: [&str; 5] = [
    "ls-files",
    "-z",
    "--cached",
    "--others",
    "--exclude-standard",
];
const IGNORED: [&str; 4] = ["check-ignore", "--no-index", "--stdin", "-z"];

pub fn files_of(root: &Path) -> Result<Vec<String>, GitError> {
    let mut files = parted(&Git::at(root).run(&KNOWN)?);
    files.sort_unstable();
    files.dedup();
    Ok(files)
}

pub fn ignored_among(root: &Path, paths: &[String]) -> Result<HashSet<String>, GitError> {
    if paths.is_empty() {
        return Ok(HashSet::new());
    }
    let asked = paths.join("\0").into_bytes();
    let told = Git::at(root).picks(&IGNORED, asked)?;
    Ok(parted(&told).into_iter().collect())
}

fn parted(told: &[u8]) -> Vec<String> {
    told.split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}
