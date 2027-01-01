use std::fs;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use crate::support::{LONG, Repo, git, mark_of, try_git, write};
use ade_git::{Brought, GitError, Halfway, Limit, bring_in, bring_in_within, under_way};

const NEVER_ENDS: &str = "while :; do sleep 0.05; done";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    TheCheck,
    TheLimit,
}

fn a_colleague_pushes(repo: &Repo, change: impl FnOnce(&std::path::Path)) {
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    let (origin, place) = (origin.to_str().unwrap(), other.to_str().unwrap());
    git(&repo.base, &["clone", "--quiet", origin, place]);
    change(&other);
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
}

fn both_worked() -> Repo {
    let repo = Repo::with_origin();
    repo.write("notes.txt", "one\n");
    repo.write("old.txt", "old\n");
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    a_colleague_pushes(&repo, |other| {
        write(other, "README.md", b"# Theirs\n");
        write(other, "theirs.txt", b"theirs\n");
        fs::remove_file(other.join("old.txt")).unwrap();
    });
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo
}

fn while_a_check_runs(
    repo: &Repo,
    hook: &str,
    last: Last,
    work: impl FnOnce(&Repo),
) -> Result<Brought, GitError> {
    while_a_check_decides(repo, hook, last, "echo refused >&2\nexit 1", work)
}

fn while_a_check_decides(
    repo: &Repo,
    hook: &str,
    last: Last,
    verdict: &str,
    work: impl FnOnce(&Repo),
) -> Result<Brought, GitError> {
    let gate = repo.base.join("gate");
    fs::create_dir(&gate).unwrap();
    let place = gate.display();
    repo.hook(
        hook,
        &format!(
            "[ -n \"$ONLY_LOOKED_AT\" ] && exit 0\ntouch '{place}/started'\nwhile [ ! -f '{place}/go' ]; do sleep 0.05; done\n{verdict}"
        ),
    );
    let looked_at = Command::new(repo.path(".git/hooks").join(hook))
        .env("ONLY_LOOKED_AT", "yes")
        .status();
    assert!(
        looked_at.unwrap().success(),
        "a new script starts slowly once"
    );
    let limit = Limit::of(LONG);
    thread::scope(|scope| {
        let brings = scope.spawn(|| bring_in_within(&repo.root, &limit));
        let patience = Instant::now() + LONG;
        while !gate.join("started").exists() {
            assert!(Instant::now() < patience, "the check never ran");
            if brings.is_finished() {
                panic!("ended before the check: {:?}", brings.join());
            }
            thread::sleep(Duration::from_millis(10));
        }
        work(repo);
        match last {
            Last::TheCheck => fs::write(gate.join("go"), "").unwrap(),
            Last::TheLimit => limit.end(),
        }
        brings.join().unwrap()
    })
}

const CHECKS: [(&str, Last); 4] = [
    ("pre-merge-commit", Last::TheCheck),
    ("pre-merge-commit", Last::TheLimit),
    ("commit-msg", Last::TheCheck),
    ("commit-msg", Last::TheLimit),
];

#[test]
fn a_new_file_somebody_adds_meanwhile_stays() {
    for (hook, last) in CHECKS {
        let repo = both_worked();
        let ended = while_a_check_runs(&repo, hook, last, |repo| {
            repo.write("agent.txt", "an hour of work\n");
            repo.git(&["add", "agent.txt"]);
        });
        assert!(ended.is_err(), "{hook}: {ended:?}");
        assert_eq!(repo.read("agent.txt"), "an hour of work\n", "{hook}");
        assert!(
            repo.git(&["ls-files", "agent.txt"]).contains("agent.txt"),
            "{hook}: it is still staged"
        );
    }
}

#[test]
fn an_edit_somebody_stages_meanwhile_stays() {
    for (hook, last) in CHECKS {
        for file in ["README.md", "notes.txt"] {
            let repo = both_worked();
            let ended = while_a_check_runs(&repo, hook, last, |repo| {
                repo.write(file, "an hour of work\n");
                repo.git(&["add", file]);
            });
            assert!(ended.is_err(), "{hook} {file}: {ended:?}");
            assert_eq!(repo.read(file), "an hour of work\n", "{hook} {file}");
            assert_eq!(
                repo.git(&["show", &format!(":{file}")]),
                "an hour of work",
                "{hook} {file}: it is still staged"
            );
        }
    }
}

#[test]
fn an_edit_nobody_staged_stays_too() {
    for (hook, last) in CHECKS {
        for file in ["theirs.txt", "old.txt", "README.md"] {
            let repo = both_worked();
            let ended = while_a_check_runs(&repo, hook, last, |repo| {
                repo.write(file, "an hour of work\n");
            });
            assert!(ended.is_err(), "{hook} {file}: {ended:?}");
            assert_eq!(repo.read(file), "an hour of work\n", "{hook} {file}");
        }
    }
}

#[test]
fn a_merge_somebody_begins_meanwhile_stays() {
    for (hook, last) in CHECKS {
        for theirs in ["side", "origin/main"] {
            let repo = both_worked();
            repo.git(&["branch", "side", "HEAD~1"]);
            repo.git(&["checkout", "--quiet", "side"]);
            repo.write("mine.txt", "from the side\n");
            repo.commit_all("side");
            repo.git(&["checkout", "--quiet", "main"]);
            let ended = while_a_check_runs(&repo, hook, last, |repo| {
                repo.git(&["reset", "--quiet", "--hard"]);
                try_git(&repo.root, &["merge", "--no-commit", "--no-ff", theirs]);
                repo.write("mine.txt", "both, resolved by hand\n");
                repo.write("README.md", "resolved by hand\n");
                repo.git(&["add", "-A"]);
            });
            assert!(ended.is_err(), "{hook} {theirs}: {ended:?}");
            assert_eq!(repo.read("mine.txt"), "both, resolved by hand\n");
            assert_eq!(repo.read("README.md"), "resolved by hand\n");
            assert_eq!(
                repo.git(&["rev-parse", "MERGE_HEAD"]),
                repo.git(&["rev-parse", theirs]),
                "{hook}: his merge still stands"
            );
        }
    }
}

#[test]
fn a_merge_somebody_begins_meanwhile_is_his_however_long_he_thinks() {
    for (hook, last) in CHECKS {
        let repo = both_worked();
        let ended = while_a_check_runs(&repo, hook, last, |repo| {
            repo.git(&["reset", "--quiet", "--hard"]);
            repo.git(&["merge", "--no-commit", "--no-ff", "origin/main"]);
        });
        assert!(ended.is_err(), "{hook}: {ended:?}");
        assert_eq!(
            repo.git(&["rev-parse", "MERGE_HEAD"]),
            repo.git(&["rev-parse", "origin/main"]),
            "{hook}: his merge still stands"
        );
        assert_eq!(repo.read("theirs.txt"), "theirs\n", "{hook}");
        assert!(
            repo.git(&["diff", "--cached", "--name-only", "HEAD"])
                .contains("theirs.txt"),
            "{hook}: what it brought is still staged"
        );
    }
}

#[test]
fn what_somebody_commits_meanwhile_stays_and_nothing_else_does() {
    for (hook, last) in CHECKS {
        let repo = both_worked();
        let ended = while_a_check_runs(&repo, hook, last, |repo| {
            repo.git(&["reset", "--quiet", "--hard"]);
            repo.write("agent.txt", "done\n");
            repo.git(&["add", "agent.txt"]);
            repo.git(&["commit", "--quiet", "--no-verify", "-m", "by an agent"]);
        });
        assert!(ended.is_err(), "{hook}: {ended:?}");
        assert_eq!(repo.git(&["log", "-1", "--format=%s"]), "by an agent");
        assert_eq!(repo.read("agent.txt"), "done\n");
        assert_eq!(repo.git(&["status", "--porcelain"]), "", "{hook}");
        assert_eq!(
            under_way(&repo.root),
            None,
            "{hook}: no merge that lies {}",
            mark_of(&repo)
        );
    }
}

#[test]
fn a_check_that_is_not_asked_any_more_leaves_no_merge_behind() {
    for (hook, last) in CHECKS {
        let repo = both_worked();
        let ended = while_a_check_runs(&repo, hook, last, |repo| {
            repo.git(&["read-tree", "-m", "-u", "HEAD"]);
            repo.git(&["checkout", "--quiet", "--force", "HEAD", "--", "."]);
            repo.write("agent.txt", "started anew\n");
            repo.git(&["add", "agent.txt"]);
        });
        assert!(ended.is_err(), "{hook}: {ended:?}");
        assert_eq!(repo.read("agent.txt"), "started anew\n");
        assert_eq!(repo.git(&["status", "--porcelain"]), "A  agent.txt");
        assert_eq!(
            under_way(&repo.root),
            None,
            "{hook}: no merge that lies {}",
            mark_of(&repo)
        );
    }
}

#[test]
fn what_stands_is_a_whole_merge_that_can_be_finished() {
    for (hook, last) in CHECKS {
        let repo = both_worked();
        let ended = while_a_check_runs(&repo, hook, last, |repo| {
            repo.write("agent.txt", "an hour of work\n");
            repo.git(&["add", "agent.txt"]);
        });
        assert!(
            matches!(ended, Err(GitError::LeftStanding(_))),
            "{hook}: {ended:?}"
        );
        assert_eq!(under_way(&repo.root), Some(Halfway::Merge), "{hook}");
        repo.git(&["commit", "--quiet", "--no-verify", "--no-edit"]);
        let parents = repo.git(&["log", "-1", "--format=%P"]);
        assert_eq!(parents.split(' ').count(), 2, "{hook}: {parents}");
        assert_eq!(repo.read("README.md"), "# Theirs\n");
        assert_eq!(repo.read("agent.txt"), "an hour of work\n");
    }
}

#[test]
fn a_conflict_is_known_before_any_file_is_touched() {
    let repo = Repo::with_origin();
    a_colleague_pushes(&repo, |other| {
        write(other, "README.md", b"# Theirs\n");
        write(other, "theirs.txt", b"theirs\n");
    });
    repo.write("README.md", "# Mine\n");
    repo.commit_all("mine");
    let before = fs::metadata(repo.path("README.md")).unwrap().modified();
    let brought = bring_in(&repo.root).unwrap();
    assert_eq!(brought, Brought::Conflicts(vec!["README.md".to_owned()]));
    let after = fs::metadata(repo.path("README.md")).unwrap().modified();
    assert_eq!(before.unwrap(), after.unwrap(), "nobody wrote the file");
}

#[test]
fn nobody_there_means_nothing_is_left_behind() {
    for (hook, last) in CHECKS {
        let repo = both_worked();
        let head = repo.git(&["rev-parse", "HEAD"]);
        let ended = while_a_check_runs(&repo, hook, last, |_| {});
        assert!(ended.is_err(), "{hook}: {ended:?}");
        assert_eq!(repo.git(&["status", "--porcelain"]), "", "{hook}");
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
        assert!(!repo.path(".git/MERGE_HEAD").exists(), "{hook}");
        assert_eq!(repo.read("old.txt"), "old\n");
        assert!(!repo.path("theirs.txt").exists(), "{hook}");
    }
}

const WAYS_BACK: [&[&str]; 3] = [
    &["reset", "--quiet", "--hard"],
    &["stash", "--quiet"],
    &[
        "restore",
        "--source=HEAD",
        "--staged",
        "--worktree",
        "--",
        ".",
    ],
];

fn takes_the_changes_back(repo: &Repo, way: &[&str]) {
    repo.git(way);
    repo.write("agent.txt", "started anew\n");
    repo.git(&["add", "agent.txt"]);
}

#[test]
fn a_merge_whose_changes_somebody_took_back_is_never_made() {
    for hook in ["pre-merge-commit", "commit-msg"] {
        for way in WAYS_BACK {
            let repo = both_worked();
            let head = repo.git(&["rev-parse", "HEAD"]);
            let ended = while_a_check_decides(&repo, hook, Last::TheCheck, NEVER_ENDS, |repo| {
                takes_the_changes_back(repo, way);
            });
            let what = format!("{hook} {}", way[0]);
            let is_told = match way[0] {
                "stash" => matches!(ended, Err(GitError::DisturbedWhileHidden)),
                _ => matches!(ended, Err(GitError::Disturbed)),
            };
            assert!(is_told, "{what}: {ended:?}");
            assert_eq!(
                repo.git(&["rev-parse", "HEAD"]),
                head,
                "{what}: a merge without their changes would lose them"
            );
            assert_eq!(repo.read("agent.txt"), "started anew\n");
            assert_eq!(repo.read("README.md"), "# Fixture\n", "{what}");
            assert_eq!(under_way(&repo.root), None, "{what} {}", mark_of(&repo));
        }
    }
}

#[test]
fn a_merge_somebody_took_back_in_the_very_last_moment_is_not_made() {
    for hook in ["pre-merge-commit", "commit-msg"] {
        for way in WAYS_BACK {
            let repo = both_worked();
            let head = repo.git(&["rev-parse", "HEAD"]);
            let ended = while_a_check_decides(&repo, hook, Last::TheCheck, "exit 0", |repo| {
                takes_the_changes_back(repo, way);
            });
            let what = format!("{hook} {}", way[0]);
            assert!(ended.is_err(), "{what}: {ended:?}");
            assert_eq!(repo.git(&["rev-parse", "HEAD"]), head, "{what}");
            assert_eq!(repo.read("agent.txt"), "started anew\n");
            assert_eq!(repo.read("README.md"), "# Fixture\n", "{what}");
            assert_eq!(under_way(&repo.root), None, "{what} {}", mark_of(&repo));
        }
    }
}

#[test]
fn one_file_put_back_does_not_take_the_merge_back() {
    let repo = both_worked();
    let ended = while_a_check_decides(
        &repo,
        "pre-merge-commit",
        Last::TheCheck,
        "sleep 1",
        |repo| {
            repo.git(&["restore", "--staged", "--worktree", "README.md"]);
        },
    );
    assert!(matches!(ended, Err(GitError::WentOn)), "{ended:?}");
    let parents = repo.git(&["log", "-1", "--format=%P"]);
    assert_eq!(parents.split(' ').count(), 2, "{parents}");
    assert_eq!(repo.git(&["status", "--porcelain"]), "M  README.md");
}

#[test]
fn a_merge_that_brings_no_file_is_not_taken_for_one_taken_back() {
    let repo = Repo::with_origin();
    a_colleague_pushes(&repo, |other| write(other, "README.md", b"# Both\n"));
    repo.write("README.md", "# Both\n");
    repo.commit_all("the same");
    let ended = while_a_check_decides(&repo, "commit-msg", Last::TheCheck, "sleep 1", |repo| {
        repo.write("agent.txt", "an hour of work\n");
        repo.git(&["add", "agent.txt"]);
    });
    assert_eq!(ended.unwrap(), Brought::Commits(1));
    assert_eq!(repo.git(&["status", "--porcelain"]), "A  agent.txt");
}

#[test]
fn a_part_of_a_merge_is_not_called_a_merge() {
    let repo = both_worked();
    let ended = while_a_check_runs(&repo, "pre-merge-commit", Last::TheLimit, |repo| {
        repo.git(&["restore", "--staged", "--worktree", "README.md"]);
    });
    assert_eq!(under_way(&repo.root), None, "{}", mark_of(&repo));
    assert!(
        matches!(ended, Err(GitError::PartlyThere(_))),
        "a commit would take the rest in as an ordinary one: {ended:?}"
    );
    assert_eq!(repo.read("theirs.txt"), "theirs\n");
    assert_eq!(repo.read("README.md"), "# Fixture\n");
}

#[test]
fn a_check_that_repairs_files_itself_does_not_stop_the_merge() {
    for hook in ["pre-merge-commit", "commit-msg"] {
        let repo = both_worked();
        let repairs = "echo repaired >> notes.txt\ngit add notes.txt\nexit 0";
        let ended = while_a_check_decides(&repo, hook, Last::TheCheck, repairs, |_| {});
        assert_eq!(ended.unwrap(), Brought::Commits(1), "{hook}");
        assert_eq!(repo.read("README.md"), "# Theirs\n");
        assert_eq!(repo.read("notes.txt"), "one\nrepaired\n");
    }
}
