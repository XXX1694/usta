use std::fs;
use std::path::PathBuf;

use ade_git::{CommitId, GitError, Pool, Slot, Wanted};

use crate::support::{self, Repo};

fn wanted(names: &[&str]) -> Vec<Wanted> {
    let one = |name: &&str| Wanted {
        holder: format!("session-{name}"),
        branch: format!("task/{name}"),
    };
    names.iter().map(one).collect()
}

fn pool(repo: &Repo, most: u8) -> Pool {
    Pool::new(&repo.root, &repo.base.join("slots"), most).unwrap()
}

fn head_of(repo: &Repo) -> CommitId {
    CommitId::parse(&repo.git(&["rev-parse", "HEAD"])).unwrap()
}

fn heads(slots: &[Slot]) -> Vec<String> {
    let head = |slot: &Slot| support::git(&slot.path, &["rev-parse", "HEAD"]);
    slots.iter().map(head).collect()
}

#[test]
fn all_copies_begin_at_one_commit_although_the_branch_went_on() {
    let repo = Repo::new();
    let base = head_of(&repo);
    let pool = pool(&repo, 12);
    let first = pool.acquire_together(&wanted(&["a"]), &base, &[]).unwrap();
    repo.write("later.txt", "later\n");
    repo.commit_all("the branch goes on");
    let all = pool
        .acquire_together(&wanted(&["a", "b", "c"]), &base, &[])
        .unwrap();
    assert_eq!(all[0].path, first[0].path, "who has a copy keeps it");
    assert_eq!(heads(&all), vec![base.to_string(); 3]);
    let branches: Vec<_> = all.iter().filter_map(|slot| slot.branch.clone()).collect();
    assert_eq!(branches, ["task/a", "task/b", "task/c"]);
    let again = pool
        .acquire_together(&wanted(&["a", "b", "c"]), &base, &[])
        .unwrap();
    let paths =
        |slots: &[Slot]| -> Vec<PathBuf> { slots.iter().map(|it| it.path.clone()).collect() };
    assert_eq!(paths(&again), paths(&all), "asking twice takes no more");
}

#[test]
fn two_free_copies_are_not_enough_for_three_and_nothing_begins() {
    let repo = Repo::new();
    let base = head_of(&repo);
    let pool = pool(&repo, 3);
    pool.acquire("session-x", "usta/x", "main", &[]).unwrap();
    let refused = pool.acquire_together(&wanted(&["a", "b", "c"]), &base, &[]);
    let few = matches!(refused, Err(GitError::TooFewSlots { needed: 3, free: 2 }));
    assert!(few, "{refused:?}");
    assert_eq!(pool.slots().unwrap().len(), 1, "no copy was made");
    assert_eq!(pool.free_for(&base).unwrap(), 2);
    let branches = repo.git(&["branch", "--list", "task/*"]);
    assert_eq!(branches, "", "and no branch");
}

#[test]
fn a_copy_that_cannot_be_made_gives_the_others_back() {
    let repo = Repo::new();
    let base = head_of(&repo);
    let pool = pool(&repo, 12);
    repo.git(&["branch", "task/b"]);
    let refused = pool.acquire_together(&wanted(&["a", "b", "c"]), &base, &[]);
    assert!(
        matches!(refused, Err(GitError::BranchExists(_))),
        "{refused:?}"
    );
    let left = pool.slots().unwrap();
    assert!(left.iter().all(|slot| slot.holder.is_none()), "{left:?}");
    assert_eq!(repo.git(&["branch", "--list", "task/a"]), "");
    assert_ne!(repo.git(&["branch", "--list", "task/b"]), "", "not ours");
    let taken = pool.acquire_together(&wanted(&["a", "c"]), &base, &[]);
    assert_eq!(
        taken.unwrap()[0].index,
        left[0].index,
        "the copy serves again"
    );
}

#[test]
fn a_copy_that_holds_work_is_not_counted_as_free() {
    let repo = Repo::new();
    let base = head_of(&repo);
    let pool = pool(&repo, 1);
    let slot = pool.acquire("session-x", "usta/x", "main", &[]).unwrap();
    pool.release(slot.index, "session-x").unwrap();
    assert_eq!(pool.free_for(&base).unwrap(), 1);
    fs::write(slot.path.join("README.md"), "an hour of work\n").unwrap();
    assert_eq!(pool.free_for(&base).unwrap(), 0);
    assert!(pool.weight_of_a_copy().unwrap() > 0);
}
