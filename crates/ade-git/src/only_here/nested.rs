use std::fs;
use std::path::{Path, PathBuf};

use crate::run::{Git, args};
use crate::{repo, snapshot};

const ENTRY: &str = ".git";
const DEEP: usize = 3;

pub(super) fn with_work_in(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    look(folder, DEEP, &mut found);
    found.sort_unstable();
    found
}

fn look(folder: &Path, deep: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let folders = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
    for entry in folders {
        let place = entry.path();
        match fs::symlink_metadata(place.join(ENTRY)).is_ok() {
            true if holds_work(&place) => found.push(place),
            true => {}
            false if deep > 1 => look(&place, deep - 1, found),
            false => {}
        }
    }
}

fn holds_work(place: &Path) -> bool {
    let is_clean = repo::open(place)
        .and_then(|repo| snapshot::statuses(&repo))
        .is_ok_and(|changes| changes.is_empty());
    let nobody_has = [
        "rev-list",
        "--max-count=1",
        "--all",
        "HEAD",
        "--not",
        "--remotes",
    ];
    let git = Git::at(place);
    let stands_on_a_branch = git
        .succeeds(&["symbolic-ref", "--quiet", "HEAD"])
        .unwrap_or(true);
    let known: &[&str] = match stands_on_a_branch {
        true => &[],
        false => &["--tags"],
    };
    let is_elsewhere = git
        .run(&args(&[&nobody_has, known]))
        .is_ok_and(|commits| commits.is_empty());
    !(is_clean && is_elsewhere)
}
