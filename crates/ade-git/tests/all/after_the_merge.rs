use std::fs;
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::own_process::ran_in_its_own_process;
use crate::support::{LONG, Repo, git, mark_of, write};
use ade_git::{Brought, GitError, Halfway, Limit, bring_in_within, under_way};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    TheHook,
    TheLimit,
}

fn behind(own_commits: bool) -> Repo {
    let repo = Repo::with_origin();
    repo.git(&["branch", "feature"]);
    repo.git(&["checkout", "--quiet", "feature"]);
    repo.write("feature.txt", "an hour of work\n");
    repo.commit_all("feature");
    repo.git(&["checkout", "--quiet", "main"]);
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    let (origin, place) = (origin.to_str().unwrap(), other.to_str().unwrap());
    git(&repo.base, &["clone", "--quiet", origin, place]);
    write(&other, "README.md", b"# Theirs\n");
    write(&other, "theirs.txt", b"theirs\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    if own_commits {
        repo.write("mine.txt", "mine\n");
        repo.commit_all("mine");
    }
    repo
}

fn while_the_last_hook_runs(
    repo: &Repo,
    last: Last,
    work: impl FnOnce(&Repo),
) -> Result<Brought, GitError> {
    let gate = repo.base.join("gate");
    fs::create_dir(&gate).unwrap();
    let place = gate.display();
    repo.hook(
        "post-merge",
        &format!(
            "[ -n \"$ONLY_LOOKED_AT\" ] && exit 0\ntouch '{place}/started'\nwhile [ ! -f '{place}/go' ]; do sleep 0.05; done"
        ),
    );
    let looked_at = Command::new(repo.path(".git/hooks/post-merge"))
        .env("ONLY_LOOKED_AT", "yes")
        .status();
    assert!(looked_at.unwrap().success());
    let limit = Limit::of(LONG);
    thread::scope(|scope| {
        let brings = scope.spawn(|| bring_in_within(&repo.root, &limit));
        while !gate.join("started").exists() {
            if brings.is_finished() {
                panic!("ended before the hook: {:?}", brings.join());
            }
            thread::sleep(Duration::from_millis(10));
        }
        work(repo);
        match last {
            Last::TheHook => fs::write(gate.join("go"), "").unwrap(),
            Last::TheLimit => limit.end(),
        }
        brings.join().unwrap()
    })
}

fn holds_the_merge(repo: &Repo, branch: &str) -> bool {
    let log = repo.git(&["log", "--format=%s", branch]);
    log.lines().any(|line| line == "from a colleague")
}

#[test]
fn a_switch_to_another_branch_moves_no_branch() {
    for own_commits in [false, true] {
        for last in [Last::TheHook, Last::TheLimit] {
            let repo = behind(own_commits);
            let feature = repo.git(&["rev-parse", "feature"]);
            let ended = while_the_last_hook_runs(&repo, last, |repo| {
                if under_way(&repo.root).is_some() {
                    repo.git(&["merge", "--quit"]);
                }
                repo.git(&["switch", "--quiet", "feature"]);
            });
            assert_eq!(repo.git(&["rev-parse", "feature"]), feature, "his branch");
            assert!(
                matches!(ended, Err(GitError::WentOn)),
                "a push would send his branch: {ended:?}"
            );
            assert_eq!(repo.git(&["branch", "--show-current"]), "feature");
            assert_eq!(repo.git(&["status", "--porcelain"]), "");
            assert_eq!(repo.read("feature.txt"), "an hour of work\n");
            assert!(holds_the_merge(&repo, "main"), "the merge is made");
        }
    }
}

#[test]
fn a_commit_somebody_makes_on_top_stays_on_its_branch() {
    for own_commits in [false, true] {
        for last in [Last::TheHook, Last::TheLimit] {
            let repo = behind(own_commits);
            let mut his = String::new();
            let ended = while_the_last_hook_runs(&repo, last, |repo| {
                repo.write("README.md", "# Fixture\n");
                repo.write("agent.txt", "an hour of work\n");
                his = repo.commit_all("by an agent");
            });
            assert_eq!(
                repo.git(&["rev-parse", "--short=7", "main"]),
                his,
                "his commit"
            );
            assert!(matches!(ended, Err(GitError::WentOn)), "{ended:?}");
            assert_eq!(repo.git(&["status", "--porcelain"]), "");
            assert!(holds_the_merge(&repo, "main"));
        }
    }
}

fn a_merge_on_another_branch_stays() {
    let repo = behind(false);
    let ended = while_the_last_hook_runs(&repo, Last::TheLimit, |repo| {
        repo.git(&["switch", "--quiet", "feature"]);
        repo.git(&["merge", "--quiet", "--no-commit", "origin/main"]);
        repo.write("README.md", "# Resolved by hand\n");
        repo.git(&["add", "-A"]);
    });
    assert!(ended.is_err(), "{ended:?}");
    assert_eq!(under_way(&repo.root), Some(Halfway::Merge));
    assert_eq!(repo.read("README.md"), "# Resolved by hand\n");
}

#[test]
fn a_merge_begun_on_another_branch_is_not_taken_for_a_leftover() {
    a_merge_on_another_branch_stays();
}

#[test]
fn git_stops_also_for_an_usta_that_was_started_in_the_background() {
    if ran_in_its_own_process() {
        return;
    }
    let before = unsafe { libc::signal(libc::SIGINT, libc::SIG_IGN) };
    assert_ne!(before, libc::SIG_ERR);
    a_merge_on_another_branch_stays();
}

#[test]
fn a_hook_that_hangs_leaves_no_merge_half_open() {
    for own_commits in [false, true] {
        let repo = behind(own_commits);
        let ended = while_the_last_hook_runs(&repo, Last::TheLimit, |_| {});
        assert_eq!(ended.unwrap(), Brought::Commits(1));
        assert_eq!(under_way(&repo.root), None, "it is made {}", mark_of(&repo));
        assert_eq!(repo.git(&["status", "--porcelain"]), "");
    }
}

#[test]
fn a_file_somebody_stages_leaves_the_merge_where_it_is() {
    for own_commits in [false, true] {
        for last in [Last::TheHook, Last::TheLimit] {
            let repo = behind(own_commits);
            let mut made = String::new();
            let ended = while_the_last_hook_runs(&repo, last, |repo| {
                made = repo.git(&["rev-parse", "main"]);
                repo.write("README.md", "# Fixture\n");
                repo.git(&["add", "README.md"]);
            });
            assert_eq!(repo.git(&["rev-parse", "main"]), made, "the merge");
            assert!(matches!(ended, Err(GitError::WentOn)), "{ended:?}");
            assert_eq!(repo.git(&["status", "--porcelain"]), "M  README.md");
        }
    }
}

#[test]
fn work_beside_the_merge_changes_nothing_about_it() {
    for own_commits in [false, true] {
        let repo = behind(own_commits);
        let ended = while_the_last_hook_runs(&repo, Last::TheHook, |repo| {
            repo.write("agent.txt", "an hour of work\n");
            repo.git(&["add", "agent.txt"]);
        });
        assert_eq!(ended.unwrap(), Brought::Commits(1));
        assert_eq!(repo.git(&["status", "--porcelain"]), "A  agent.txt");
        assert!(holds_the_merge(&repo, "main"));
    }
}
