use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

use crate::only_here::is_a_build_git_ignores;
use crate::private::is_private;

const MOST_LOOKED_AT: usize = 1_000;
const DEEPEST: usize = 4;
const OF_GIT: &str = ".git";

pub(super) fn private_within(root: &Path, ignored: &[PathBuf]) -> Vec<PathBuf> {
    let folders = ignored
        .iter()
        .filter(|folder| is_worth_a_look(root, folder));
    folders
        .flat_map(|folder| within_one(root, folder))
        .collect()
}

pub(super) fn private_below(root: &Path) -> Vec<PathBuf> {
    within_one(root, Path::new(""))
}

fn is_worth_a_look(root: &Path, folder: &Path) -> bool {
    !folder.ends_with(OF_GIT) && !is_a_build_git_ignores(&root.join(folder))
}

fn within_one(root: &Path, folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut looked_at = 0;
    let mut ahead = VecDeque::from([(folder.to_path_buf(), 1)]);
    while let Some((folder, depth)) = ahead.pop_front() {
        for entry in fs::read_dir(root.join(&folder))
            .into_iter()
            .flatten()
            .flatten()
        {
            looked_at += 1;
            if looked_at > MOST_LOOKED_AT {
                return found;
            }
            let path = folder.join(entry.file_name());
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                if depth < DEEPEST && is_worth_a_look(root, &path) {
                    ahead.push_back((path, depth + 1));
                }
            } else if is_private(&path.to_string_lossy()) {
                found.push(path);
            }
        }
    }
    found
}
