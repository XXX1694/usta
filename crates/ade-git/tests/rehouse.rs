#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;

use ade_git::{Pool, rehouse, snapshot};
use support::Repo;

#[test]
fn worktrees_follow_a_project_that_was_moved() {
    let repo = Repo::new();
    let slots = repo.base.join("slots");
    let before = Pool::new(&repo.root, &slots, 2).unwrap();
    let slot = before.acquire("first", "usta/one", "main", &[]).unwrap();
    fs::write(slot.path.join("draft.txt"), "unsaved work\n").unwrap();

    let moved = repo.base.join("другое место");
    fs::rename(&repo.root, &moved).unwrap();
    assert!(
        snapshot(&slot.path).is_err(),
        "the worktree lost its repository"
    );

    assert!(rehouse(&repo.root, &moved, &slots).unwrap());

    assert!(!snapshot(&slot.path).unwrap().files.is_empty());
    let after = Pool::find(&moved, &slots, 2).unwrap().unwrap();
    let kept = after.slots().unwrap();
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].path, slot.path);
    assert_eq!(kept[0].branch.as_deref(), Some("usta/one"));
    assert!(kept[0].dirty);
    let next = after.acquire("second", "usta/two", "main", &[]).unwrap();
    assert_ne!(next.path, slot.path);
}

#[test]
fn a_project_without_worktrees_has_nothing_to_bring_along() {
    let repo = Repo::new();
    let moved = repo.base.join("moved");
    fs::rename(&repo.root, &moved).unwrap();
    assert!(!rehouse(&repo.root, &moved, &repo.base.join("slots")).unwrap());
}
