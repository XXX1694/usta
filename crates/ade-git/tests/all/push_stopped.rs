use std::fs;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use crate::support::{Repo, wait_for};
use ade_git::{GitError, Limit, push, push_within};

const PATIENCE: Duration = Duration::from_secs(30);

fn alive(process: &str) -> bool {
    let asked = Command::new("/bin/kill").args(["-0", process]).output();
    asked.unwrap().status.success()
}

fn goes_away(process: &str) -> bool {
    let deadline = Instant::now() + PATIENCE;
    while alive(process) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    !alive(process)
}

#[test]
fn a_push_that_hangs_is_stopped_by_hand_and_sends_nothing() {
    let repo = Repo::with_origin();
    repo.write("notes.txt", "one\n");
    let made = repo.commit_all("notes");
    let child = repo.base.join("child.pid");
    let hangs = format!("sleep 600 &\necho $! > '{}'\nwait", child.display());
    repo.hook("pre-push", &hangs);
    let there = |repo: &Repo| repo.git(&["rev-parse", "--short=7", "origin/main"]);
    let before = there(&repo);
    let limit = Limit::of(PATIENCE * 20);

    let (stopped, took) = thread::scope(|scope| {
        let pushes = scope.spawn(|| push_within(&repo.root, &limit));
        wait_for(&child);
        limit.end();
        let ended = Instant::now();
        (pushes.join().unwrap(), ended.elapsed())
    });

    let act = match stopped {
        Err(GitError::TimedOut(act)) => act,
        other => panic!("{other:?}"),
    };
    assert!(act.starts_with("push"), "{act}");
    assert!(took < PATIENCE, "{took:?}");
    assert!(goes_away(fs::read_to_string(&child).unwrap().trim()));
    repo.git(&["fetch", "--quiet", "origin"]);
    assert_eq!(there(&repo), before, "nothing arrived");

    fs::remove_file(repo.path(".git/hooks/pre-push")).unwrap();
    push(&repo.root).unwrap();
    repo.git(&["fetch", "--quiet", "origin"]);
    assert_eq!(
        there(&repo),
        made,
        "and the same push goes through afterwards"
    );
}
