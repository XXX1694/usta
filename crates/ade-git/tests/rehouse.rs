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

    assert!(rehouse(&moved, &slots).unwrap());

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
    assert!(!rehouse(&moved, &repo.base.join("slots")).unwrap());
}

#[test]
fn a_foreign_repository_does_not_get_the_worktrees_of_this_project() {
    let (shop, cart) = (Repo::new(), Repo::new());
    let slots = shop.base.join("slots");
    let pool = Pool::new(&shop.root, &slots, 2).unwrap();
    let mine = pool.acquire("first", "usta/one", "main", &[]).unwrap();
    fs::write(mine.path.join("draft.txt"), "unsaved work\n").unwrap();
    let theirs = Pool::new(&cart.root, &slots, 2).unwrap();
    let other = theirs.acquire("second", "usta/two", "main", &[]).unwrap();
    let points_to = fs::read_to_string(mine.path.join(".git")).unwrap();

    assert!(!rehouse(&cart.root, &slots).unwrap());

    assert_eq!(
        fs::read_to_string(mine.path.join(".git")).unwrap(),
        points_to
    );
    assert_eq!(
        snapshot(&mine.path).unwrap().branch.as_deref(),
        Some("usta/one")
    );
    assert_eq!(
        snapshot(&other.path).unwrap().branch.as_deref(),
        Some("usta/two")
    );
    let bare = Repo::new();
    assert!(!rehouse(&bare.root, &slots).unwrap());
    assert!(Pool::find(&bare.root, &slots, 2).unwrap().is_none());
}

#[test]
fn worktrees_are_found_also_after_a_wrong_place_was_tried_first() {
    let (shop, cart) = (Repo::new(), Repo::new());
    let slots = shop.base.join("slots");
    let pool = Pool::new(&shop.root, &slots, 2).unwrap();
    let slot = pool.acquire("first", "usta/one", "main", &[]).unwrap();
    let moved = shop.base.join("moved/shop");
    fs::create_dir(moved.parent().unwrap()).unwrap();
    fs::rename(&shop.root, &moved).unwrap();

    assert!(!rehouse(&cart.root, &slots).unwrap());
    assert!(rehouse(&moved, &slots).unwrap());
    assert!(!rehouse(&cart.root, &slots).unwrap());

    let again = shop.base.join("again");
    fs::rename(&moved, &again).unwrap();
    assert!(rehouse(&again, &slots).unwrap());
    let kept = Pool::find(&again, &slots, 2).unwrap().unwrap();
    assert_eq!(kept.slots().unwrap()[0].path, slot.path);

    fs::rename(&again, &shop.root).unwrap();
    assert!(rehouse(&shop.root, &slots).unwrap());
    assert_eq!(
        snapshot(&slot.path).unwrap().branch.as_deref(),
        Some("usta/one"),
        "back where it began"
    );
}
