use std::fs;
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

use ade_git::{Brought, GitError, Limit, bring_in, bring_in_within, under_way};

use crate::support::{Repo, git, plain_git, wait_for, write};

const HIS: &str = "2222222222222222222222222222222222222222";

struct Live(Child);

impl Live {
    fn with_all_it_starts(command: &mut Command) -> Self {
        Self(command.process_group(0).spawn().unwrap())
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        if let Ok(group) = i32::try_from(self.0.id()) {
            unsafe { libc::killpg(group, libc::SIGKILL) };
        }
        self.0.wait().ok();
    }
}

fn behind() -> Repo {
    let repo = Repo::with_origin();
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    let ends = [origin.to_str().unwrap(), other.to_str().unwrap()];
    git(&repo.base, &["clone", "--quiet", ends[0], ends[1]]);
    write(&other, "theirs.txt", b"theirs\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo
}

fn locks_in(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(locks_in(&path));
        } else if path.extension().is_some_and(|end| end == "lock") {
            found.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    found.sort();
    found
}

#[test]
fn a_git_that_is_stopped_while_the_branch_moves_leaves_no_lock() {
    let repo = behind();
    let head = repo.git(&["rev-parse", "HEAD"]);
    let here = repo.base.join("here");
    let moves = "test \"$1 $ref\" = 'prepared refs/heads/main'";
    let does = format!(
        "while read -r old new ref; do {moves} && {{ touch '{}'; while :; do sleep 0.05; done; }}; done; exit 0",
        here.display()
    );
    repo.hook("reference-transaction", &does);
    let ended = thread::scope(|scope| {
        scope.spawn(|| {
            wait_for(&here);
            assert!(locks_in(&repo.path(".git")).contains(&"main.lock".to_owned()));
            write(&repo.root, ".git/MERGE_HEAD", HIS.as_bytes());
        });
        bring_in(&repo.root)
    });
    assert!(ended.is_err(), "{ended:?}");
    assert_eq!(locks_in(&repo.path(".git")), [""; 0]);
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    repo.git(&["branch", "still-works"]);
}

#[test]
fn locks_of_a_git_that_usta_had_to_kill_do_not_stop_the_next_merge() {
    let repo = behind();
    let left = [
        "ORIG_HEAD.lock",
        "HEAD.lock",
        "index.lock",
        "refs/heads/main.lock",
    ];
    let makes = left.map(|lock| format!(": > .git/{lock}\n")).concat();
    repo.hook(
        "pre-merge-commit",
        &format!("{makes}while :; do sleep 0.05; done"),
    );
    let ended = bring_in_within(&repo.root, &Limit::of(Duration::from_secs(1)));
    assert!(ended.is_err(), "{ended:?}");
    assert_eq!(locks_in(&repo.path(".git")), [""; 0], "{ended:?}");
    assert_eq!(under_way(&repo.root), None);
    fs::remove_file(repo.path(".git/hooks/pre-merge-commit")).unwrap();
    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Commits(1));
}

#[test]
fn a_lock_of_a_git_that_lives_is_left_to_it() {
    let repo = behind();
    let (here, his) = (repo.base.join("here"), repo.base.join("his"));
    let holds = format!(
        "test -n \"$HOLDS_IT\" || exit 0\ntouch '{}'\nwhile :; do sleep 0.05; done",
        his.display()
    );
    repo.hook("reference-transaction", &holds);
    repo.hook(
        "pre-merge-commit",
        &format!("touch '{}'\nwhile :; do sleep 0.05; done", here.display()),
    );
    let (ended, live) = thread::scope(|scope| {
        let live = scope.spawn(|| {
            wait_for(&here);
            let mut resets = plain_git(&repo.root, &["reset", "--quiet", "--soft", "HEAD"]);
            let resets = resets.env("HOLDS_IT", "1").stderr(Stdio::null());
            let live = Live::with_all_it_starts(resets);
            wait_for(&his);
            live
        });
        let limit = Limit::of(Duration::from_secs(4));
        (bring_in_within(&repo.root, &limit), live.join().unwrap())
    });
    assert!(matches!(ended, Err(GitError::MergeStopped(_))), "{ended:?}");
    assert_eq!(locks_in(&repo.path(".git")), ["ORIG_HEAD.lock"]);
    drop(live);
}

#[test]
fn a_lock_older_than_the_merge_is_named_and_left() {
    let repo = behind();
    write(&repo.root, ".git/ORIG_HEAD.lock", b"");
    thread::sleep(Duration::from_millis(50));
    let ended = bring_in(&repo.root);
    let Err(GitError::Command { stderr, .. }) = &ended else {
        panic!("{ended:?}");
    };
    assert!(stderr.contains("ORIG_HEAD.lock"), "{stderr}");
    assert_eq!(locks_in(&repo.path(".git")), ["ORIG_HEAD.lock"]);
}
