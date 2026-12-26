use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::support;
use crate::support::Repo;
use ade_git::{Collected, GitError, Holders, MergeOutcome, NotReady, Pool, Slot, snapshot};

const NOW: Duration = Duration::ZERO;
const A_DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn project() -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "target/\n");
    repo.write("shared.txt", "base\n");
    repo.commit_all("project");
    repo
}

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

fn worktrees(repo: &Repo) -> usize {
    repo.git(&["worktree", "list", "--porcelain"])
        .lines()
        .filter(|line| line.starts_with("worktree "))
        .count()
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn a_finished_slot_merges_into_the_main_worktree() {
    let repo = project();
    let pool = pool(&repo, 2);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");
    repo.write("untracked-notes.txt", "the user's own scratch file\n");

    let outcome = pool.merge(1, "main").unwrap();

    let head = repo.git(&["rev-parse", "--short=7", "HEAD"]);
    assert_eq!(outcome, MergeOutcome::Merged { commit: head });
    assert_eq!(repo.read("feature.txt"), "feature\n");
    assert_eq!(
        repo.git(&["log", "-1", "--format=%P"]).split(' ').count(),
        2
    );
    assert_eq!(
        repo.git(&["log", "-1", "--format=%s"]),
        "Merge branch 'usta/a'"
    );
    assert_eq!(pool.slots().unwrap()[0].ahead, 0);
    assert_eq!(pool.merge(1, "main").unwrap(), MergeOutcome::UpToDate);
    pool.release(1, "session-a").unwrap();
    assert!(pool.recyclable(1, "main").unwrap());
}

#[test]
fn a_conflicting_merge_is_aborted_and_names_the_files() {
    let repo = project();
    let pool = pool(&repo, 2);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "shared.txt", "theirs\n", "Change in the slot");
    commit_in(&slot, "clean.txt", "no conflict here\n", "Another file");
    repo.write("shared.txt", "ours\n");
    let before = repo.commit_all("Change on main");

    let outcome = pool.merge(1, "main").unwrap();

    assert_eq!(
        outcome,
        MergeOutcome::Conflicts(vec!["shared.txt".to_owned()])
    );
    assert!(snapshot(&repo.root).unwrap().is_clean());
    assert_eq!(repo.git(&["rev-parse", "--short=7", "HEAD"]), before);
    assert_eq!(repo.read("shared.txt"), "ours\n");
    assert!(!repo.path(".git/MERGE_HEAD").exists());
    assert!(!repo.path("clean.txt").exists());
    assert_eq!(pool.slots().unwrap()[0].ahead, 2);
}

#[test]
fn a_merge_needs_a_clean_main_worktree_on_the_target_branch() {
    let repo = project();
    let pool = pool(&repo, 2);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");
    let before = repo.git(&["rev-parse", "HEAD"]);

    repo.write("shared.txt", "half-finished edit\n");
    let dirty = pool.merge(1, "main");
    repo.write("shared.txt", "base\n");
    let elsewhere = pool.merge(1, "release");
    repo.git(&["checkout", "--quiet", "--detach"]);
    let detached = pool.merge(1, "main");
    repo.git(&["switch", "--quiet", "main"]);

    assert!(matches!(
        dirty,
        Err(GitError::MainNotReady(NotReady::Uncommitted))
    ));
    assert!(matches!(
        elsewhere,
        Err(GitError::MainNotReady(NotReady::OnAnotherBranch { current, into }))
            if current == "main" && into == "release"
    ));
    assert!(matches!(
        detached,
        Err(GitError::MainNotReady(NotReady::Detached))
    ));
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
    assert!(!repo.path("feature.txt").exists());
}

#[test]
fn a_slot_with_uncommitted_work_is_not_merged() {
    let repo = project();
    let pool = pool(&repo, 2);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");
    support::write(
        &slot.path,
        "not-yet-added.txt",
        b"new file the agent forgot\n",
    );

    assert!(matches!(pool.merge(1, "main"), Err(GitError::SlotDirty)));
    assert!(matches!(
        pool.merge(2, "main"),
        Err(GitError::NoSuchSlot(2))
    ));
    assert!(!repo.path("feature.txt").exists());
}

#[test]
fn collecting_removes_free_clean_merged_slots_and_keeps_the_rest() {
    let repo = project();
    let pool = pool(&repo, 4);
    let free = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    let dirty = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    let busy = pool.acquire("session-c", "usta/c", "main", &[]).unwrap();
    let unmerged = pool.acquire("session-d", "usta/d", "main", &[]).unwrap();
    support::write(&free.path, "target/cache.bin", b"only an ignored cache");
    support::write(&dirty.path, "shared.txt", b"edited and never committed\n");
    commit_in(&unmerged, "feature.txt", "feature\n", "Not merged yet");
    for (index, holder) in [(1, "session-a"), (2, "session-b"), (4, "session-d")] {
        pool.release(index, holder).unwrap();
    }
    let in_use = Holders::now(vec!["session-c".to_owned()]);

    let patient = pool.collect(&in_use, A_DAY).unwrap();
    assert_eq!(patient, Collected::default());
    assert_eq!(pool.slots().unwrap().len(), 4);

    let collected = pool.collect(&in_use, NOW).unwrap();

    assert_eq!(
        collected,
        Collected {
            removed: vec![1],
            kept_dirty: vec![2, 4],
            ..Collected::default()
        }
    );
    assert!(!free.path.exists());
    assert_eq!(
        fs::read_to_string(dirty.path.join("shared.txt")).unwrap(),
        "edited and never committed\n"
    );
    assert!(busy.path.join("shared.txt").exists());
    assert!(unmerged.path.join("feature.txt").exists());
    assert_eq!(worktrees(&repo), 4);
    assert_eq!(
        names(pool.home()),
        ["pool.lock", "slot-2", "slot-3", "slot-3.lease", "slot-4"]
    );
    let indices: Vec<u8> = pool
        .slots()
        .unwrap()
        .iter()
        .map(|slot| slot.index)
        .collect();
    assert_eq!(indices, [2, 3, 4]);
    let next = pool.acquire("session-e", "usta/e", "main", &[]).unwrap();
    assert_eq!(next.index, 1);
}

#[test]
fn a_slot_of_a_vanished_session_is_collected_once_it_is_clean() {
    let repo = project();
    let pool = pool(&repo, 2);
    let slot = pool
        .acquire("crashed-session", "usta/a", "main", &[])
        .unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");

    assert_eq!(pool.collect(&nobody(), NOW).unwrap().kept_dirty, [1]);
    assert_eq!(
        pool.merge(1, "main").unwrap(),
        MergeOutcome::Merged {
            commit: repo.git(&["rev-parse", "--short=7", "HEAD"]),
        }
    );
    let collected = pool.collect(&nobody(), NOW).unwrap();

    assert_eq!(collected.removed, [1]);
    assert!(!slot.path.exists());
    assert_eq!(names(pool.home()), ["pool.lock"]);
    assert_eq!(worktrees(&repo), 1);
    assert_eq!(repo.git(&["branch", "--list", "usta/a"]), "usta/a");
}

#[test]
fn leftover_folders_are_removed_only_when_nothing_is_lost_with_them() {
    let repo = project();
    let pool = pool(&repo, 4);
    let home = pool.home().to_path_buf();
    support::write(&home, "slot-1/shared.txt", b"base\n");
    fs::create_dir_all(home.join("slot-1/half/made")).unwrap();
    support::write(&home, "slot-2/.git", b"gitdir: /somewhere/else\n");
    support::write(&home, "slot-2/work.txt", b"someone's work");
    support::write(&home, "notes/keep.txt", b"not a slot");
    support::write(&home, "slot-x/keep.txt", b"not a slot either");
    support::write(&home, "slot-07/keep.txt", b"not a slot name the pool makes");
    let outside = repo.base.join("outside");
    support::write(&outside, "precious.txt", b"must survive");
    std::os::unix::fs::symlink(&outside, home.join("slot-3")).unwrap();

    let collected = pool.collect(&nobody(), NOW).unwrap();

    assert_eq!(
        collected,
        Collected {
            removed: vec![1],
            kept_dirty: vec![2],
            ..Collected::default()
        }
    );
    assert_eq!(
        names(&home),
        [
            "notes",
            "pool.lock",
            "slot-07",
            "slot-2",
            "slot-3",
            "slot-x"
        ]
    );
    assert_eq!(
        fs::read_to_string(outside.join("precious.txt")).unwrap(),
        "must survive"
    );
    assert!(matches!(pool.usage(3), Err(GitError::OutsidePool(_))));
    let created = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    assert_eq!(created.index, 1);
}

#[test]
fn a_pool_is_found_only_after_it_was_made() {
    let repo = project();
    let home = repo.base.join("slots");

    assert!(Pool::find(&repo.root, &home, 2).unwrap().is_none());
    assert!(!home.exists());

    let made = pool(&repo, 2);
    made.acquire("session-a", "usta/a", "main", &[]).unwrap();
    let found = Pool::find(&repo.root, &home, 2).unwrap().unwrap();

    assert_eq!(found.home(), made.home());
    assert_eq!(found.slots().unwrap().len(), 1);
    assert!(Pool::find(&repo.base, &home, 2).is_err());
}

#[test]
fn a_slot_goes_from_one_session_to_the_next_with_everything_in_it() {
    let repo = project();
    let pool = pool(&repo, 2);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");
    support::write(&slot.path, "shared.txt", b"half done\n");
    support::write(&slot.path, "new.txt", b"nobody added it\n");

    let strangers = ["session-c".to_owned()];
    assert_eq!(pool.hands_over(1, &strangers, "session-b").unwrap(), None);
    let from = ["session-c".to_owned(), "session-a".to_owned()];
    let given = pool.hands_over(1, &from, "session-b").unwrap().unwrap();
    assert_eq!(given.path, slot.path);
    assert_eq!(given.holder.as_deref(), Some("session-b"));
    assert_eq!(given.branch.as_deref(), Some("usta/a"));
    assert_eq!((given.ahead, given.dirty), (1, true));
    let read = |name: &str| fs::read_to_string(slot.path.join(name)).unwrap();
    assert_eq!(read("shared.txt"), "half done\n");
    assert_eq!(read("new.txt"), "nobody added it\n");

    let back = pool.reacquire(1, "session-b", "usta/a", "main").unwrap();
    assert_eq!(back.holder.as_deref(), Some("session-b"));
    assert!(matches!(
        pool.reacquire(1, "session-a", "usta/a", "main"),
        Err(GitError::SlotTaken(1))
    ));
}

#[test]
fn a_session_gets_its_own_slot_back_unless_another_took_it() {
    let repo = project();
    let pool = pool(&repo, 2);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    commit_in(&slot, "feature.txt", "feature\n", "Add the feature");

    let held = pool.reacquire(1, "session-a", "usta/a", "main").unwrap();
    assert_eq!(held.path, slot.path);
    assert_eq!(held.ahead, 1);
    assert!(matches!(
        pool.reacquire(1, "session-b", "usta/b", "main"),
        Err(GitError::SlotTaken(1))
    ));

    pool.merge(1, "main").unwrap();
    pool.release(1, "session-a").unwrap();
    let back = pool.reacquire(1, "session-a", "usta/a", "main").unwrap();
    assert_eq!(back.holder.as_deref(), Some("session-a"));
    assert_eq!(back.branch.as_deref(), Some("usta/a"));

    pool.release(1, "session-a").unwrap();
    let other = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    assert_eq!(other.index, 1);
    assert!(matches!(
        pool.reacquire(1, "session-a", "usta/a", "main"),
        Err(GitError::SlotTaken(1))
    ));
    assert_eq!(
        support::git(&other.path, &["rev-parse", "--abbrev-ref", "HEAD"]),
        "usta/b"
    );
    assert!(matches!(
        pool.reacquire(2, "session-a", "usta/a", "main"),
        Err(GitError::NoSuchSlot(2))
    ));
}
