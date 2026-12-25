use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::support;
use crate::support::Repo;
use ade_git::{Watch, changes, snapshot, watch};

const STEP: Duration = Duration::from_millis(50);
const CALM: Duration = Duration::from_millis(1200);
const PATIENCE: Duration = Duration::from_secs(60);
const A_KEY: Duration = Duration::from_millis(100);
const A_PAUSE: Duration = Duration::from_millis(200);

#[derive(Clone, Default)]
struct Calls(Arc<AtomicUsize>);

impl Calls {
    fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }

    fn calm_count(&self) -> usize {
        let deadline = Instant::now() + PATIENCE;
        let mut seen = self.count();
        let mut since = Instant::now();
        while since.elapsed() < CALM {
            assert!(Instant::now() < deadline, "the watcher never calmed down");
            thread::sleep(STEP);
            if self.count() != seen {
                seen = self.count();
                since = Instant::now();
            }
        }
        seen
    }

    fn wait_past(&self, earlier: usize) {
        let deadline = Instant::now() + PATIENCE;
        while self.count() <= earlier {
            assert!(Instant::now() < deadline, "the watcher stayed silent");
            thread::sleep(STEP);
        }
    }
}

fn start(root: &Path) -> (Watch, Calls) {
    let calls = Calls::default();
    let counter = calls.clone();
    let watch = watch(root, move || {
        counter.0.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();
    calls.calm_count();
    (watch, calls)
}

fn ignoring_repo() -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "build/\n");
    repo.write("src/main.txt", "main\n");
    repo.write("build/old.o", "old\n");
    repo.commit_all("layout");
    repo
}

#[test]
fn a_burst_of_writes_is_reported_once() {
    let repo = ignoring_repo();
    let (_watch, calls) = start(&repo.root);
    let before = calls.count();

    for number in 0..40 {
        repo.write(&format!("src/file-{number}.txt"), "burst\n");
    }
    repo.write("src/main.txt", "main, edited\n");

    calls.wait_past(before);
    assert_eq!(calls.calm_count(), before + 1);
}

#[test]
fn separate_changes_are_reported_separately() {
    let repo = ignoring_repo();
    let (_watch, calls) = start(&repo.root);
    let before = calls.count();

    repo.write("src/main.txt", "first edit\n");
    calls.wait_past(before);
    let after_first = calls.calm_count();
    fs::remove_file(repo.path("src/main.txt")).unwrap();
    calls.wait_past(after_first);

    assert_eq!(after_first, before + 1);
    assert_eq!(calls.calm_count(), before + 2);
}

#[test]
fn a_commit_made_with_the_command_line_is_reported() {
    let repo = ignoring_repo();
    let (_watch, calls) = start(&repo.root);
    let before = calls.count();

    repo.git(&[
        "commit",
        "--quiet",
        "--allow-empty",
        "-m",
        "only the history moves",
    ]);

    calls.wait_past(before);
    let after_commit = calls.calm_count();
    repo.git(&["branch", "--quiet", "side"]);
    calls.wait_past(after_commit);
}

#[test]
fn a_long_burst_is_reported_while_it_is_still_going() {
    let repo = ignoring_repo();
    let typed = repo.root.join("src/main.txt");
    let reported = Arc::new(Mutex::new(Vec::new()));
    let hears = Arc::clone(&reported);
    let _watch = watch(&repo.root, move || {
        let words = fs::read_to_string(&typed).unwrap_or_default();
        hears.lock().unwrap().push(words);
    })
    .unwrap();
    let reports = || reported.lock().unwrap().len();

    let deadline = Instant::now() + PATIENCE;
    let (mut number, mut before, mut wrote) = (0, reports(), Instant::now());
    while reports() < before + 2 {
        assert!(Instant::now() < deadline, "a long burst is never reported");
        number += 1;
        repo.write("src/main.txt", &format!("still typing {number}\n"));
        if wrote.elapsed() > A_PAUSE {
            before = reports();
        }
        wrote = Instant::now();
        thread::sleep(A_KEY);
    }

    let last = "the last words\n";
    repo.write("src/main.txt", last);
    while reported.lock().unwrap().last().map(String::as_str) != Some(last) {
        assert!(Instant::now() < deadline + PATIENCE, "the end is not told");
        thread::sleep(STEP);
    }
}

#[test]
fn ignored_folders_and_git_internals_stay_silent() {
    let repo = ignoring_repo();
    let (_watch, calls) = start(&repo.root);
    let before = calls.count();

    for number in 0..25 {
        repo.write(&format!("build/out-{number}.o"), "object\n");
    }
    repo.write("build/deep/er/cache.bin", "cache\n");
    repo.write(".git/objects/zz/not-a-real-object", "noise\n");
    repo.write(".git/index.lock", "lock\n");
    fs::remove_file(repo.path(".git/index.lock")).unwrap();
    repo.write(".git/refs/heads/main.lock", "lock\n");
    fs::remove_file(repo.path(".git/refs/heads/main.lock")).unwrap();
    repo.write(".git/usta/reverted/20260101T000000Z-1.patch", "patch\n");
    repo.write(".git/logs/extra", "log\n");

    assert_eq!(calls.calm_count(), before);

    repo.write("src/main.txt", "a real change\n");
    calls.wait_past(before);
}

#[test]
fn a_folder_ignored_after_the_watch_started_is_learned() {
    let repo = ignoring_repo();
    let (_watch, calls) = start(&repo.root);
    let before = calls.count();

    repo.write(".gitignore", "build/\ncache/\n");
    calls.wait_past(before);
    let after_rule = calls.calm_count();
    for number in 0..10 {
        repo.write(&format!("cache/entry-{number}"), "cached\n");
    }
    let after_first_writes = calls.calm_count();
    for number in 10..30 {
        repo.write(&format!("cache/entry-{number}"), "cached\n");
    }

    assert!(after_first_writes <= after_rule + 1);
    assert_eq!(calls.calm_count(), after_first_writes);
}

#[test]
fn a_linked_worktree_reports_its_own_files_and_commits() {
    let repo = Repo::new();
    let linked = repo.worktree("linked", "feature");
    let (_watch, calls) = start(&linked);
    let before = calls.count();

    support::write(&linked, "note.txt", b"note\n");
    calls.wait_past(before);
    let after_write = calls.calm_count();
    support::git(&linked, &["add", "-A"]);
    calls.wait_past(after_write);
    let after_add = calls.calm_count();
    support::git(&linked, &["commit", "--quiet", "-m", "note"]);
    calls.wait_past(after_add);
    let after_commit = calls.calm_count();

    repo.write("main-only.txt", "elsewhere\n");
    assert_eq!(calls.calm_count(), after_commit);
}

#[test]
fn dropping_a_watch_stops_its_reports_and_its_thread() {
    let repo = ignoring_repo();
    let calls = Calls::default();

    for round in 0..25 {
        let counter = calls.clone();
        let watch = watch(&repo.root, move || {
            counter.0.fetch_add(1, Ordering::SeqCst);
        })
        .unwrap();
        repo.write("src/main.txt", &format!("round {round}\n"));
        drop(watch);
    }
    let settled = calls.calm_count();
    repo.write("src/main.txt", "after the last drop\n");

    assert_eq!(calls.calm_count(), settled);
}

#[test]
fn reading_the_repository_from_the_callback_does_not_wake_the_watcher() {
    let repo = ignoring_repo();
    let calls = Calls::default();
    let counter = calls.clone();
    let root = repo.root.clone();
    let _watch = watch(&repo.root, move || {
        counter.0.fetch_add(1, Ordering::SeqCst);
        snapshot(&root).unwrap();
        changes(&root).unwrap();
    })
    .unwrap();
    let before = calls.calm_count();

    repo.write("src/main.txt", "edited while the app is listening\n");
    repo.write("src/brand-new.txt", "new\n");
    calls.wait_past(before);

    assert_eq!(calls.calm_count(), before + 1);
}

#[test]
fn only_repositories_can_be_watched() {
    let plain = tempfile::tempdir().unwrap();

    assert!(watch(plain.path(), || {}).is_err());
}
