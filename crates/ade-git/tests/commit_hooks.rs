#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use ade_git::{GitError, commit, commit_within, stage};
use support::Repo;

const LIMITS: [u64; 4] = [1, 4, 12, 30];
const PATIENCE: Duration = Duration::from_secs(30);

fn hook(repo: &Repo, name: &str, body: &str) {
    let path = repo.path(".git/hooks").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn edited() -> Repo {
    let repo = Repo::new();
    repo.write("notes.txt", "one\n");
    repo
}

fn alive(process: &str) -> bool {
    Command::new("/bin/kill")
        .args(["-0", process])
        .output()
        .unwrap()
        .status
        .success()
}

fn written(path: &Path) -> String {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let text = fs::read_to_string(path).unwrap_or_default();
        if text.ends_with('\n') {
            return text.trim().to_owned();
        }
        assert!(
            Instant::now() < deadline,
            "{} was not written",
            path.display()
        );
        thread::sleep(Duration::from_millis(20));
    }
}

fn within_a_limit_the_hook_starts_in(
    repo: &Repo,
    sign: &Path,
) -> (Result<String, GitError>, Duration) {
    for limit in LIMITS.map(Duration::from_secs) {
        repo.write("notes.txt", &format!("{limit:?}\n"));
        let started = Instant::now();
        let answer = commit_within(&repo.root, "Never", limit);
        if sign.exists() {
            return (answer, started.elapsed().saturating_sub(limit));
        }
    }
    panic!("the hook never started");
}

#[test]
fn a_hook_that_never_ends_is_stopped_with_everything_it_started() {
    let repo = edited();
    let child = repo.base.join("child.pid");
    hook(
        &repo,
        "pre-commit",
        &format!("sleep 600 &\necho $! > '{}'\nwait", child.display()),
    );
    let before = repo.git(&["rev-parse", "HEAD"]);

    let (refused, stopping) = within_a_limit_the_hook_starts_in(&repo, &child);

    assert!(
        matches!(refused, Err(GitError::CommitStopped(_))),
        "{refused:?}"
    );
    assert!(stopping < PATIENCE);
    assert!(!alive(&written(&child)));
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
    stage(&repo.root, "notes.txt").unwrap();
}

#[test]
fn a_stopped_hook_gets_time_to_put_back_what_it_moved_away() {
    let repo = edited();
    let restored = repo.base.join("restored");
    let sign = repo.base.join("started");
    hook(
        &repo,
        "pre-commit",
        &format!(
            "trap 'sleep 1; echo back > \"{}\"; exit 1' INT\necho > '{}'\nwhile true; do sleep 0.1; done",
            restored.display(),
            sign.display()
        ),
    );

    let (refused, _) = within_a_limit_the_hook_starts_in(&repo, &sign);

    assert!(matches!(refused, Err(GitError::CommitStopped(_))));
    assert_eq!(
        fs::read_to_string(&restored).unwrap_or_default().trim(),
        "back"
    );
}

#[test]
fn a_hook_that_ignores_the_interrupt_is_killed() {
    let repo = edited();
    let own = repo.base.join("own.pid");
    hook(
        &repo,
        "pre-commit",
        &format!(
            "trap '' INT TERM\necho $$ > '{}'\nwhile true; do sleep 0.1; done",
            own.display()
        ),
    );

    let (refused, stopping) = within_a_limit_the_hook_starts_in(&repo, &own);

    assert!(matches!(refused, Err(GitError::CommitStopped(_))));
    assert!(stopping < PATIENCE);
    assert!(!alive(&written(&own)));
}

#[test]
fn a_refusing_hook_is_quoted_without_the_message_of_the_commit() {
    let repo = edited();
    hook(&repo, "pre-commit", "echo 'lint: 3 problems' >&2\nexit 1");

    let refused = commit(&repo.root, "A long message\n\nWith a body.").unwrap_err();

    let said = refused.to_string();
    assert!(said.contains("lint: 3 problems"), "{said}");
    assert!(!said.contains("A long message"), "{said}");

    hook(&repo, "pre-commit", "exit 1");
    let silent = commit(&repo.root, "Again").unwrap_err().to_string();
    assert_eq!(silent, "git commit failed");
}

#[test]
fn a_hook_that_leaves_something_running_does_not_hold_the_commit() {
    let repo = edited();
    let child = repo.base.join("child.pid");
    hook(
        &repo,
        "post-commit",
        &format!("sleep 600 &\necho $! > '{}'", child.display()),
    );
    let started = Instant::now();

    let made = commit(&repo.root, "Made").unwrap();

    assert!(started.elapsed() < PATIENCE);
    assert_eq!(made, repo.git(&["rev-parse", "--short=7", "HEAD"]));
    let left = written(&child);
    assert!(alive(&left));
    Command::new("/bin/kill").arg(&left).status().unwrap();

    repo.write("notes.txt", "two\n");
    hook(
        &repo,
        "pre-commit",
        &format!(
            "sleep 600 &\necho $! > '{}'\necho 'no' >&2\nexit 1",
            child.display()
        ),
    );
    let started = Instant::now();
    let refused = commit(&repo.root, "Refused").unwrap_err().to_string();
    assert!(started.elapsed() < PATIENCE);
    assert!(refused.contains("no"), "{refused}");
    Command::new("/bin/kill")
        .arg(written(&child))
        .status()
        .unwrap();
}

#[test]
fn a_commit_that_was_made_counts_even_when_the_hook_after_it_never_ends() {
    let repo = edited();
    let sign = repo.base.join("started");
    hook(
        &repo,
        "post-commit",
        &format!("echo > '{}'\nsleep 600", sign.display()),
    );
    let before = repo.git(&["rev-parse", "--short=7", "HEAD"]);

    let (made, _) = within_a_limit_the_hook_starts_in(&repo, &sign);

    assert_ne!(made.unwrap(), before);
    assert_eq!(repo.git(&["log", "-1", "--format=%s"]), "Never");
}
