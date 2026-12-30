use std::time::Duration;

use crate::support;
use crate::support::Repo;
use ade_git::{Collected, Holders, Pool, Slot, push};

const NOW: Duration = Duration::ZERO;

fn nobody() -> Holders {
    Holders::now(Vec::new())
}

fn pool(repo: &Repo, max_slots: u8) -> Pool {
    Pool::new(&repo.root, &repo.base.join("slots"), max_slots).unwrap()
}

fn commit_in(slot: &Slot, path: &str, content: &str, message: &str) {
    support::write(&slot.path, path, content.as_bytes());
    support::git(&slot.path, &["add", "-A"]);
    support::git(&slot.path, &["commit", "--quiet", "-m", message]);
}

#[test]
fn a_lease_taken_after_the_holders_were_listed_is_neither_released_nor_collected() {
    let repo = Repo::new();
    let pool = pool(&repo, 2);
    let listed_before = nobody();
    let slot = pool
        .acquire("late-session", "usta/late", "main", &[])
        .unwrap();

    assert_eq!(pool.settle(&listed_before).unwrap(), Vec::<u8>::new());
    assert_eq!(
        pool.collect(&listed_before, NOW).unwrap(),
        Collected::default()
    );
    assert!(slot.path.is_dir());
    assert_eq!(
        pool.slots().unwrap()[0].holder.as_deref(),
        Some("late-session")
    );

    let still_running = Holders::now(vec!["late-session".to_owned()]);
    assert_eq!(pool.settle(&still_running).unwrap(), Vec::<u8>::new());
    assert_eq!(
        pool.collect(&still_running, NOW).unwrap(),
        Collected::default()
    );

    assert_eq!(pool.settle(&nobody()).unwrap(), [1]);
    assert_eq!(pool.slots().unwrap()[0].holder, None);
    assert_eq!(pool.collect(&nobody(), NOW).unwrap().removed, [1]);
    assert!(!slot.path.exists());
}

#[test]
fn a_departed_session_keeps_its_slot_while_it_holds_edits_or_commits_nobody_else_has() {
    let repo = Repo::new();
    let pool = pool(&repo, 2);
    let edited = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    let ahead = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    support::write(&edited.path, "notes.txt", b"not committed\n");
    commit_in(&ahead, "feature.txt", "feature\n", "Add the feature");

    assert_eq!(pool.settle(&nobody()).unwrap(), Vec::<u8>::new());

    let holders: Vec<_> = pool
        .slots()
        .unwrap()
        .into_iter()
        .map(|slot| slot.holder)
        .collect();
    assert_eq!(
        holders,
        [Some("session-a".to_owned()), Some("session-b".to_owned())]
    );
}

#[test]
fn a_slot_whose_commits_are_pushed_is_let_go_and_serves_the_next_session() {
    let repo = Repo::with_origin();
    let pool = pool(&repo, 1);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");
    let unpushed = pool.slots().unwrap().remove(0);
    assert_eq!((unpushed.ahead, unpushed.published), (1, false));
    assert_eq!(pool.settle(&nobody()).unwrap(), Vec::<u8>::new());

    push(&slot.path).unwrap();

    let pushed = pool.slots().unwrap().remove(0);
    assert_eq!((pushed.ahead, pushed.published), (1, true));
    assert_eq!(pool.settle(&nobody()).unwrap(), [1]);
    let next = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    assert_eq!((next.index, next.branch.as_deref()), (1, Some("usta/b")));
    assert!(!next.path.join("feature.txt").exists());
    assert_eq!(
        repo.git(&["log", "-1", "--format=%s", "usta/a"]),
        "Add the feature"
    );
}

#[test]
fn a_pushed_slot_nobody_uses_is_removed_and_its_branch_stays() {
    let repo = Repo::with_origin();
    let pool = pool(&repo, 1);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");
    assert_eq!(pool.collect(&nobody(), NOW).unwrap().kept_dirty, [1]);

    push(&slot.path).unwrap();

    assert_eq!(pool.collect(&nobody(), NOW).unwrap().removed, [1]);
    assert!(!slot.path.exists());
    assert_eq!(
        repo.git(&["log", "-1", "--format=%s", "usta/a"]),
        "Add the feature"
    );
}

#[test]
fn a_copy_of_somebody_who_only_answered_does_not_fill_the_pool() {
    let repo = Repo::new();
    repo.write("src/lib.txt", "library\n");
    repo.commit_all("project");
    let home = repo.base.join("slots");
    let pool = Pool::new(&repo.root, &home, 1).unwrap();
    let first = pool.acquire("answered", "usta/a", "main", &[]).unwrap();
    let both = || Holders::now(vec!["answered".to_owned()]);

    assert_eq!(pool.holding_nothing(&both()).unwrap(), 0, "it is at work");
    assert!(pool.who_hold_nothing(&both()).unwrap().is_empty());
    let resting = both().resting(vec!["answered".to_owned()]);
    assert_eq!(pool.holding_nothing(&resting).unwrap(), 1);
    assert_eq!(pool.who_hold_nothing(&resting).unwrap(), ["answered"]);
    let wider = Pool::new(&repo.root, &home, 2).unwrap();
    let next = wider.acquire("next", "usta/b", "main", &[]).unwrap();
    assert_eq!(next.index, 2);
    assert_eq!(next.holder.as_deref(), Some("next"));
    assert!(
        first.path.join("src/lib.txt").exists(),
        "nobody lost a folder"
    );

    support::write(&first.path, "src/lib.txt", b"changed\n");
    assert_eq!(pool.holding_nothing(&resting).unwrap(), 0, "it keeps work");
    assert!(pool.who_hold_nothing(&resting).unwrap().is_empty());
}
