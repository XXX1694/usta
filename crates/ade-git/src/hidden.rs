use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::error::GitError;
use crate::foresight::{changed, names_in};
use crate::run::{Git, args};

const AT_ONCE: usize = 200;
const HIDDEN: [&str; 5] = [
    "ls-files",
    "-z",
    "--others",
    "--ignored",
    "--exclude-standard",
];

pub(crate) fn in_the_way(root: &Path, comes: &str) -> Result<Vec<String>, GitError> {
    let added = changed(&Git::at(root), "A", "HEAD", comes)?;
    let met: BTreeSet<&str> = added
        .iter()
        .filter_map(|path| what_stands_at(root, path))
        .collect();
    let met: Vec<&str> = met.into_iter().collect();
    let git = Git::at(root).literal();
    let mut private = Vec::new();
    for some in met.chunks(AT_ONCE) {
        private.extend(names_in(&git.run(&args(&[&HIDDEN, &["--"], some]))?));
    }
    Ok(private)
}

fn what_stands_at<'a>(root: &Path, path: &'a str) -> Option<&'a str> {
    if fs::symlink_metadata(root.join(path)).is_ok() {
        return Some(path);
    }
    let mut above = path;
    while let Some((folder, _)) = above.rsplit_once('/') {
        if let Ok(found) = fs::symlink_metadata(root.join(folder)) {
            return (!found.is_dir()).then_some(folder);
        }
        above = folder;
    }
    None
}
