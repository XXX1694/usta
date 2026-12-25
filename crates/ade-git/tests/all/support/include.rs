use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use ade_git::{Collected, Holders, INCLUDE_LIST, LeftOut, Pool, Slot, WhyLeftOut};

use super::{Repo, git};

pub const LEAK: &str = "USTA_LEAK_7f3a";

pub fn project(list: &str) -> Repo {
    let repo = Repo::new();
    repo.write(
        ".gitignore",
        ".env*\nnode_modules/\n*.key\nsecrets/\nvault\nlink-*\n*.log\n",
    );
    repo.write(INCLUDE_LIST, list);
    repo.commit_all("project");
    repo
}

pub fn pool(repo: &Repo, most: u8) -> Pool {
    Pool::new(&repo.root, &repo.base.join("slots"), most).unwrap()
}

pub fn given(pool: &Pool, holder: &str) -> Slot {
    let branch = format!("usta/{holder}");
    pool.acquire(holder, &branch, "main", &[]).unwrap()
}

pub fn given_again(pool: &Pool, slot: &Slot, holder: &str) -> Slot {
    let before = slot.holder.clone().unwrap();
    assert!(pool.release(slot.index, &before).unwrap());
    let again = given(pool, holder);
    assert_eq!(again.index, slot.index, "the same worktree");
    again
}

pub fn read(slot: &Slot, path: &str) -> String {
    fs::read_to_string(slot.path.join(path)).unwrap()
}

pub fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o777
}

pub fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

pub fn left(slot: &Slot) -> Vec<(&str, WhyLeftOut)> {
    let left = slot.left_out.iter();
    left.map(|LeftOut { path, why, .. }| (path.as_str(), *why))
        .collect()
}

pub fn is_clean(slot: &Slot) {
    assert_eq!(git(&slot.path, &["status", "--porcelain"]), "");
}

pub fn nobody_since_long(pool: &Pool) -> Collected {
    let nobody = Holders::now(Vec::new());
    pool.collect(&nobody, Duration::ZERO).unwrap()
}
