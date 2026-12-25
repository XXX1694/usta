use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::Duration;

use ade_git::{Collected, Fate, GitError, Holders, OnlyHere, Pool, Slot};

use crate::support::{self, Repo};

const NOW: Duration = Duration::ZERO;

fn project() -> Repo {
    let repo = Repo::new();
    repo.write(
        ".gitignore",
        ".env*\ntarget/\nnode_modules\n/data/\n/заметки/\n*.log\n*.sqlite\n",
    );
    repo.write("shared.txt", "base\n");
    repo.commit_all("project");
    repo
}

fn nobody() -> Holders {
    Holders::now(Vec::new())
}

fn pool(repo: &Repo) -> Pool {
    Pool::new(&repo.root, &repo.base.join("slots"), 4).unwrap()
}

fn left(pool: &Pool, seed: &[&str]) -> Slot {
    let seed: Vec<String> = seed.iter().map(|name| (*name).to_owned()).collect();
    let slot = pool.acquire("session-a", "usta/a", "main", &seed).unwrap();
    pool.release(slot.index, "session-a").unwrap();
    slot
}

fn found(pool: &Pool) -> OnlyHere {
    pool.only_here(1, |_| {}).unwrap()
}

fn rows(only_here: &OnlyHere) -> Vec<(&str, usize)> {
    only_here
        .found
        .iter()
        .map(|own| (own.path.as_str(), own.files))
        .collect()
}

fn removed() -> Collected {
    Collected {
        removed: vec![1],
        ..Collected::default()
    }
}

fn kept_for_its_files() -> Collected {
    Collected {
        kept_files: vec![1],
        ..Collected::default()
    }
}

#[test]
fn a_file_git_ignores_keeps_its_worktree_until_a_person_decides() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::write(&slot.path, ".env.local", b"KEY=only here\n");

    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), kept_for_its_files());

    assert_eq!(
        fs::read_to_string(slot.path.join(".env.local")).unwrap(),
        "KEY=only here\n"
    );
    assert_eq!(rows(&found(&pool)), [(".env.local", 1)]);
    assert_eq!(found(&pool).bytes(), 14);
}

#[test]
fn what_a_build_makes_does_not_keep_a_worktree() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::write(&slot.path, "target/debug/app", b"made");
    support::write(&slot.path, "web/node_modules/left/index.js", b"fetched");
    support::write(&slot.path, "data/node_modules/right/index.js", b"fetched");
    fs::create_dir_all(slot.path.join("data/empty")).unwrap();
    symlink(slot.path.join("target"), slot.path.join("node_modules")).unwrap();

    assert!(found(&pool).is_empty(), "{:?}", found(&pool));
    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), removed());
    assert!(!slot.path.exists());
}

#[test]
fn every_name_is_found_and_taken_out_whole() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    let nested = slot.path.join("data/другой проект");
    support::write(&slot.path, ".env", b"KEY=1\n");
    support::write(&slot.path, "отчёт за май.log", "привет\n".as_bytes());
    support::write(&slot.path, "заметки/список дел/я.txt", b"one\n");
    support::write(&slot.path, "заметки/node_modules/made.bin", b"made");
    fs::create_dir_all(&nested).unwrap();
    support::git(&nested, &["init", "--quiet"]);
    support::write(&nested, "work.txt", b"work\n");
    support::git(&nested, &["add", "-A"]);
    support::git(&nested, &["commit", "--quiet", "-m", "Work of its own"]);
    let outside = repo.base.join("outside.txt");
    fs::write(&outside, "stays\n").unwrap();
    symlink(&outside, slot.path.join("link.log")).unwrap();

    let seen = found(&pool);
    let shown: Vec<&str> = rows(&seen).iter().map(|(path, _)| *path).collect();
    assert_eq!(
        shown,
        [
            ".env",
            "data",
            "link.log",
            "заметки/список дел/я.txt",
            "отчёт за май.log",
        ]
    );
    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), kept_for_its_files());

    let place = pool
        .remove(1, &nobody(), (&seen, Fate::MovedOut))
        .unwrap()
        .unwrap();

    assert!(!slot.path.exists());
    assert!(place.starts_with(pool.home().join("kept")), "{place:?}");
    let name = place.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("usta-a 20"), "{name}");
    let read = |path: &str| fs::read_to_string(place.join(path)).unwrap();
    assert_eq!(read(".env"), "KEY=1\n");
    assert_eq!(read("отчёт за май.log"), "привет\n");
    assert_eq!(read("заметки/список дел/я.txt"), "one\n");
    assert!(!place.join("заметки/node_modules").exists());
    assert_eq!(fs::read_link(place.join("link.log")).unwrap(), outside);
    assert_eq!(fs::read_to_string(&outside).unwrap(), "stays\n");
    let moved = place.join("data/другой проект");
    assert_eq!(
        support::git(&moved, &["log", "-1", "--format=%s"]),
        "Work of its own"
    );
    assert_eq!(support::git(&moved, &["status", "--porcelain"]), "");
    assert_eq!(repo.git(&["branch", "--list", "usta/a"]), "usta/a");
    assert!(pool.slots().unwrap().is_empty());
}

#[test]
fn a_folder_usta_brought_keeps_a_worktree_only_for_what_changed_in_it() {
    let repo = project();
    for number in 0..20 {
        repo.write(&format!("data/part {number}/row.bin"), "brought\n");
    }
    let pool = pool(&repo);
    let slot = left(&pool, &["data"]);
    assert!(slot.path.join("data/part 7/row.bin").exists());
    fs::remove_dir_all(repo.path("data")).unwrap();
    assert!(found(&pool).is_empty(), "{:?}", found(&pool));

    support::write(&slot.path, "data/part 7/row.bin", b"changed here\n");
    support::write(&slot.path, "data/part 9/new.bin", b"made here\n");

    let seen = found(&pool);
    assert_eq!(rows(&seen), [("data", 2)]);
    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), kept_for_its_files());
    let place = pool
        .remove(1, &nobody(), (&seen, Fate::MovedOut))
        .unwrap()
        .unwrap();
    assert_eq!(
        fs::read_to_string(place.join("data/part 7/row.bin")).unwrap(),
        "changed here\n"
    );
    assert!(place.join("data/part 9/new.bin").exists());
    assert!(!place.join("data/part 1").exists());
}

#[test]
fn a_folder_somebody_moved_in_is_not_taken_for_a_brought_one() {
    let repo = project();
    repo.write("data/row.bin", "brought\n");
    let elsewhere = repo.base.join("old work");
    support::write(&elsewhere, "years ago.txt", b"dear\n");
    let pool = pool(&repo);
    let slot = left(&pool, &["data"]);
    fs::rename(&elsewhere, slot.path.join("data/old work")).unwrap();

    assert_eq!(rows(&found(&pool)), [("data/old work/years ago.txt", 1)]);
}

#[test]
fn a_file_the_project_has_too_does_not_keep_a_worktree() {
    let repo = project();
    repo.write(".env", "KEY=1\n");
    symlink("shared.txt", repo.path("same.log")).unwrap();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::write(&slot.path, ".env", b"KEY=1\n");
    symlink("shared.txt", slot.path.join("same.log")).unwrap();
    assert!(found(&pool).is_empty());

    support::write(&slot.path, ".env", b"KEY=2\n");
    assert_eq!(rows(&found(&pool)), [(".env", 1)]);
    support::write(&slot.path, ".env", b"KEY=1\nMORE=2\n");
    assert_eq!(rows(&found(&pool)), [(".env", 1)]);

    support::write(&slot.path, ".env", b"KEY=1\n");
    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), removed());
}

#[test]
fn ten_thousand_files_are_one_line_of_the_list() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    for number in 0..10_000 {
        let path = format!("data/{}/{number}.bin", number % 100);
        support::write(&slot.path, &path, b"four");
    }

    let seen = found(&pool);

    assert_eq!(rows(&seen), [("data", 10_000)]);
    assert_eq!((seen.files(), seen.bytes()), (10_000, 40_000));
    let place = pool
        .remove(1, &nobody(), (&seen, Fate::MovedOut))
        .unwrap()
        .unwrap();
    assert_eq!(fs::read_dir(place.join("data")).unwrap().count(), 100);
    let taken: Vec<_> = pool.taken_out().unwrap();
    assert_eq!(taken.len(), 1);
    assert_eq!(taken[0].path, place);
    assert!(taken[0].bytes >= 40_000);
}

#[test]
fn only_what_the_person_saw_is_deleted() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::write(&slot.path, "data/a.txt", b"seen\n");
    let seen = found(&pool);
    support::write(&slot.path, "dev.sqlite", b"written after the list\n");

    let refused = pool.remove(1, &nobody(), (&seen, Fate::Deleted));

    let Err(GitError::ChangedMeanwhile(paths)) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(paths, ["data/a.txt", "dev.sqlite"]);
    assert!(slot.path.join("data/a.txt").exists());

    let seen = found(&pool);
    support::write(&slot.path, "data/a.txt", b"SEEN\n");
    assert!(matches!(
        pool.remove(1, &nobody(), (&seen, Fate::Deleted)),
        Err(GitError::ChangedMeanwhile(_))
    ));
    let seen = found(&pool);
    assert_eq!(
        pool.remove(1, &nobody(), (&seen, Fate::Deleted)).unwrap(),
        None
    );
    assert!(!slot.path.exists());
    assert!(pool.taken_out().unwrap().is_empty());
}

#[test]
fn a_worktree_somebody_works_in_is_never_removed_by_an_old_answer() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::write(&slot.path, "data/a.txt", b"seen\n");
    let seen = found(&pool);
    let asked = nobody();

    support::write(&slot.path, "shared.txt", b"edited\n");
    assert!(matches!(
        pool.remove(1, &asked, (&seen, Fate::Deleted)),
        Err(GitError::SlotDirty)
    ));
    support::git(&slot.path, &["checkout", "--quiet", "--", "shared.txt"]);
    pool.reacquire(1, "session-b", "usta/a", "main").unwrap();
    assert!(matches!(
        pool.remove(1, &asked, (&seen, Fate::Deleted)),
        Err(GitError::SlotTaken(1))
    ));
    assert!(found(&pool).is_empty(), "a worktree in use is not listed");
    assert!(slot.path.join("data/a.txt").exists());
}

#[test]
fn what_usta_wrote_itself_leaves_before_the_files_are_counted() {
    let repo = project();
    repo.write(".gitignore", ".claude/\n");
    repo.commit_all("ignore the settings");
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::write(&slot.path, ".claude/settings.local.json", b"{}\n");
    let leave = |path: &Path| {
        fs::remove_file(path.join(".claude/settings.local.json")).ok();
    };

    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), kept_for_its_files());
    assert_eq!(rows(&found(&pool)), [(".claude/settings.local.json", 1)]);
    assert_eq!(
        pool.collect_after(&nobody(), NOW, leave).unwrap(),
        removed()
    );
}

#[test]
fn an_edit_git_was_told_not_to_see_keeps_a_worktree() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::git(
        &slot.path,
        &["update-index", "--assume-unchanged", "shared.txt"],
    );
    support::write(&slot.path, "shared.txt", b"my own port\n");

    assert_eq!(pool.collect(&nobody(), NOW).unwrap().kept_dirty, [1]);
    assert!(slot.path.exists());
}

#[test]
fn a_worktree_inside_a_worktree_stays_one_after_it_is_taken_out() {
    let repo = project();
    repo.write(".gitignore", ".claude/worktrees/\n");
    repo.commit_all("ignore the inner worktrees");
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    let inner = slot.path.join(".claude/worktrees/side");
    let add = ["worktree", "add", "--quiet", "-b", "side"];
    support::git(&slot.path, &[&add[..], &[inner.to_str().unwrap()]].concat());
    support::write(&inner, "half.txt", b"not committed\n");

    let seen = found(&pool);
    let place = pool
        .remove(1, &nobody(), (&seen, Fate::MovedOut))
        .unwrap()
        .unwrap();

    repo.git(&["worktree", "prune"]);
    let moved = place.join(".claude/worktrees/side");
    assert_eq!(
        support::git(&moved, &["status", "--porcelain"]),
        "?? half.txt"
    );
    assert_eq!(support::git(&moved, &["branch", "--show-current"]), "side");
}

#[test]
fn the_patches_kept_for_an_undo_outlive_the_worktree() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    support::write(&slot.path, "notes.txt", b"forgotten by a session\n");
    let next = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    assert_eq!(next.index, 1);
    assert!(!next.path.join("notes.txt").exists());
    pool.release(1, "session-b").unwrap();

    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), removed());

    let shelf = repo.path(".git/usta/reverted");
    let patches: Vec<String> = fs::read_dir(shelf)
        .unwrap()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect();
    assert_eq!(patches.len(), 1);
    assert!(patches[0].contains("+forgotten by a session"));
}

#[test]
fn a_base_that_was_given_does_not_keep_its_worktree_however_it_changed() {
    let repo = project();
    let pool = pool(&repo);
    let slot = left(&pool, &[]);
    for file in ["dev.sqlite", "dev.sqlite-wal.log", "own.sqlite"] {
        support::write(&slot.path, file, b"rows of ships\n");
    }
    let given = ["dev.sqlite".to_owned()];
    ade_git::bases_are_given(&slot.path, &given).unwrap();
    assert_eq!(
        rows(&found(&pool)),
        [("dev.sqlite-wal.log", 1), ("own.sqlite", 1)],
        "only what was given"
    );
    for file in ["dev.sqlite-wal.log", "own.sqlite"] {
        fs::remove_file(slot.path.join(file)).unwrap();
    }
    support::write(&slot.path, "dev.sqlite", b"and what the agent wrote\n");
    assert_eq!(pool.collect(&nobody(), NOW).unwrap(), removed());
}
