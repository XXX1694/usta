use std::fs;
use std::io::Write as _;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ade_git::{Brought, GitError, Halfway, Limit, bring_in, bring_in_within, under_way};

use crate::support::{LONG, Repo, git, mark_of, try_git, wait_for, write};

const RUNS: &str = "USTA_TRIES_A_MERGE_IN";
const CHECKS: [&str; 3] = ["pre-merge-commit", "prepare-commit-msg", "commit-msg"];
const THEIRS: &str = "refs/remotes/origin/main";

fn both(first: impl FnOnce(&Repo), theirs: impl FnOnce(&Path), mine: impl FnOnce(&Repo)) -> Repo {
    let repo = Repo::with_origin();
    repo.write("a.txt", "one\n");
    repo.write("dir/old.txt", &"line of the old file\n".repeat(20));
    first(&repo);
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    let (origin, other) = (repo.base.join("origin.git"), repo.base.join("colleague"));
    let ends = [origin.to_str().unwrap(), other.to_str().unwrap()];
    git(&repo.base, &["clone", "--quiet", ends[0], ends[1]]);
    theirs(&other);
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    repo.write("mine.txt", "mine\n");
    mine(&repo);
    repo.commit_all("mine");
    repo.git(&["fetch", "--quiet", "origin"]);
    repo
}

fn plain() -> Repo {
    let theirs = |other: &Path| {
        write(other, "a.txt", b"two\n");
        write(other, "new.txt", b"new\n");
    };
    both(|_| {}, theirs, |_| {})
}

fn picture(root: &Path) -> (Vec<u8>, String) {
    let commit = try_git(root, &["cat-file", "commit", "HEAD"]).stdout;
    let is_who = |line: &&[u8]| !line.starts_with(b"committer ") && !line.starts_with(b"author ");
    let lines: Vec<&[u8]> = commit.split(|byte| *byte == b'\n').filter(is_who).collect();
    let looks_again = "git ls-files -z | xargs -0 touch -h -t 200001010000 2>/dev/null; true";
    let looked = Command::new("sh")
        .args(["-c", looks_again])
        .current_dir(root)
        .status();
    assert!(looked.unwrap().success());
    (lines.join(&b'\n'), git(root, &["status", "--porcelain"]))
}

fn merges_like_git(what: &str, make: impl Fn() -> Repo) {
    for hooks in [false, true] {
        let repo = make();
        for hook in CHECKS.iter().filter(|_| hooks) {
            if !repo.path(&format!(".git/hooks/{hook}")).exists() {
                repo.hook(hook, "exit 0");
            }
        }
        let head = repo.git(&["rev-parse", "HEAD"]);
        let done = try_git(&repo.root, &["merge", "--quiet", "--no-edit", THEIRS]);
        let by_git = done.status.success().then(|| picture(&repo.root));
        try_git(&repo.root, &["merge", "--abort"]);
        repo.git(&["reset", "--quiet", "--hard", &head]);
        let brought = bring_in(&repo.root);
        let by_usta = match &brought {
            Ok(Brought::Commits(_)) => Some(picture(&repo.root)),
            _ => None,
        };
        assert_eq!(by_usta, by_git, "{what}, hooks {hooks}: {brought:?}");
    }
}

fn set(repo: Repo, key: &str, value: &str) -> Repo {
    repo.git(&["config", key, value]);
    repo
}

#[test]
fn the_settings_of_a_merge_count() {
    let renamed = || {
        let longer = format!("{}tail\n", "line of the old file\n".repeat(20));
        let theirs = |other: &Path| drop(git(other, &["mv", "dir/old.txt", "dir/new.txt"]));
        both(|_| {}, theirs, |repo| repo.write("dir/old.txt", &longer))
    };
    for (key, value) in [("merge.renames", "false"), ("merge.renameLimit", "1")] {
        merges_like_git(key, || set(renamed(), key, value));
    }
    for value in ["true", "false"] {
        merges_like_git("merge.directoryRenames", || {
            let repo = both(
                |repo| repo.write("dir/two.txt", &"second\n".repeat(20)),
                |other| drop(git(other, &["mv", "dir", "lib"])),
                |repo| repo.write("dir/added.txt", "added\n"),
            );
            set(repo, "merge.directoryRenames", value)
        });
    }
    merges_like_git("merge.log", || set(plain(), "merge.log", "true"));
    merges_like_git("autostash", || set(plain(), "merge.autostash", "true"));
    for value in ["--signoff", "--log", "--no-verify", "-m Custom"] {
        merges_like_git(value, || set(plain(), "branch.main.mergeOptions", value));
    }
    merges_like_git("commit.cleanup", || {
        let repo = set(plain(), "commit.cleanup", "strip");
        repo.hook("commit-msg", "echo '# told by a tool' >> \"$1\"");
        repo
    });
    merges_like_git("a message that is not UTF-8", || {
        let repo = set(plain(), "i18n.commitEncoding", "ISO-8859-1");
        repo.hook("commit-msg", "printf 'Caf\\351\\n' > \"$1\"");
        repo
    });
}

#[test]
fn the_files_of_a_merge_come_as_git_writes_them() {
    merges_like_git("drivers", || {
        let repo = both(
            |repo| {
                repo.write(".gitattributes", "*.lst merge=union\n*.drv merge=mine\n");
                repo.write("x.lst", "0\n");
                repo.write("y.drv", "0\n");
            },
            |other| {
                write(other, "x.lst", b"0\ntheirs\n");
                write(other, "y.drv", b"theirs\n");
            },
            |repo| {
                repo.write("x.lst", "0\nmine\n");
                repo.write("y.drv", "mine\n");
            },
        );
        set(repo, "merge.mine.driver", "cat %B >> %A")
    });
    merges_like_git("a file becomes a folder", || {
        let theirs = |other: &Path| {
            fs::remove_file(other.join("t")).unwrap();
            write(other, "t/in.txt", b"in\n");
            symlink("a.txt", other.join("link")).unwrap();
        };
        both(|repo| repo.write("t", "file\n"), theirs, |_| {})
    });
    merges_like_git("only the case of a name", || {
        let theirs = |other: &Path| drop(git(other, &["mv", "-f", "Read.txt", "READ.txt"]));
        both(|repo| repo.write("Read.txt", "text\n"), theirs, |_| {})
    });
    merges_like_git("line ends the history has otherwise", || {
        let theirs = |other: &Path| {
            write(other, ".git/info/attributes", b"*.csv -text\n");
            write(other, "table.csv", b"a;b\r\nc;d\r\n");
        };
        both(
            |repo| repo.write(".gitattributes", "*.csv text\n"),
            theirs,
            |_| {},
        )
    });
    merges_like_git("a notebook whose output is cleaned away", || {
        let repo = both(
            |repo| repo.write(".gitattributes", "*.nb filter=strip\n"),
            |other| write(other, "work.nb", b"code\noutput: 42\n"),
            |_| {},
        );
        repo.git(&["config", "filter.strip.clean", "grep -v ^output || true"]);
        set(repo, "filter.strip.smudge", "cat")
    });
}

#[test]
fn a_submodule_stays_where_it_is() {
    for recurse in ["false", "true"] {
        for hook in ["exit 0", "exit 1"] {
            let library = Repo::new();
            let first = library.git(&["rev-parse", "HEAD"]);
            library.write("lib.txt", "2\n");
            library.commit_all("second");
            let second = library.git(&["rev-parse", "HEAD"]);
            let repo = both(
                |repo| {
                    let from = library.root.to_str().unwrap();
                    let allowed = ["-c", "protocol.file.allow=always", "submodule", "--quiet"];
                    repo.git(&[&allowed[..], &["add", from, "lib"]].concat());
                    git(&repo.path("lib"), &["checkout", "--quiet", &first]);
                },
                |other| {
                    let bump = format!("160000,{second},lib");
                    git(other, &["update-index", "--cacheinfo", &bump]);
                    git(other, &["commit", "--quiet", "-m", "a newer library"]);
                    git(other, &["config", "submodule.lib.ignore", "all"]);
                    write(other, "b.txt", b"b\n");
                },
                |_| {},
            );
            let repo = set(repo, "submodule.recurse", recurse);
            write(&repo.path("lib"), "wip.txt", b"mine\n");
            repo.hook("commit-msg", hook);
            let brought = bring_in(&repo.root);
            assert_eq!(brought.is_ok(), hook == "exit 0", "{recurse}: {brought:?}");
            assert_eq!(git(&repo.path("lib"), &["rev-parse", "HEAD"]), first);
            assert_eq!(repo.read("lib/wip.txt"), "mine\n");
        }
    }
}

fn is_whole(repo: &Repo, head: &str, what: &str) {
    assert_ne!(repo.git(&["rev-parse", "HEAD"]), head, "{what}");
    let parents = repo.git(&["log", "-1", "--format=%P"]);
    assert_eq!(parents.split(' ').count(), 2, "{what}");
    assert_eq!(repo.git(&["status", "--porcelain"]), "", "{what}");
    assert_eq!(under_way(&repo.root), None, "{what}");
    assert!(!repo.path(".git/index.lock").exists(), "{what}");
    assert_eq!(repo.read("new.txt"), "new\n", "{what}");
}

fn waits_in(repo: &Repo, at: &str, here: &Path, go: &Path) {
    let waits = format!(
        "touch '{}'; while [ ! -e '{}' ]; do sleep 0.05; done",
        here.display(),
        go.display()
    );
    match at {
        "smudge" => {
            let slow = format!("cat; {waits}");
            repo.git(&["config", "filter.slow.smudge", &slow]);
            write(&repo.root, ".git/info/attributes", b"new.txt filter=slow\n");
            repo.hook("commit-msg", "exit 0");
        }
        "reference-transaction" => {
            let only = "test \"$1 $ref\" = 'prepared refs/heads/main'";
            let does =
                format!("while read -r old new ref; do {only} && {{ {waits}; }}; done; exit 0");
            repo.hook(at, &does);
        }
        _ => repo.hook(at, &waits),
    }
}

#[test]
fn a_merge_is_finished_also_when_usta_is_gone() {
    if let Some(root) = std::env::var_os(RUNS) {
        ade_git::isolate();
        let _ = bring_in(Path::new(&root));
        return;
    }
    let points = [
        "smudge",
        "pre-merge-commit",
        "prepare-commit-msg",
        "commit-msg",
        "reference-transaction",
    ];
    for at in points {
        let repo = plain();
        let head = repo.git(&["rev-parse", "HEAD"]);
        let (here, go) = (repo.base.join("here"), repo.base.join("go"));
        waits_in(&repo, at, &here, &go);
        let mut usta = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "merge_tries::a_merge_is_finished_also_when_usta_is_gone",
            ])
            .env(RUNS, &repo.root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        wait_for(&here);
        usta.kill().unwrap();
        usta.wait().unwrap();
        fs::write(&go, "").unwrap();
        let begun = Instant::now();
        while repo.git(&["rev-parse", "HEAD"]) == head || under_way(&repo.root).is_some() {
            assert!(begun.elapsed() < LONG, "{at}: git did not go on alone");
            thread::sleep(Duration::from_millis(20));
        }
        is_whole(&repo, &head, at);
        assert_eq!(bring_in(&repo.root).unwrap(), Brought::Nothing, "{at}");
    }
}

#[test]
fn somebody_who_holds_the_index_for_a_moment_is_waited_for() {
    for refuses in [false, true] {
        let repo = plain();
        let head = repo.git(&["rev-parse", "HEAD"]);
        let holds = "touch .git/index.lock; (sleep 0.4; rm -f .git/index.lock) >/dev/null 2>&1 &";
        let ends = if refuses { "exit 1" } else { "exit 0" };
        repo.hook("commit-msg", &format!("{holds}\n{ends}"));
        let ended = bring_in(&repo.root);
        assert_eq!(ended.is_err(), refuses, "{ended:?}");
        match refuses {
            false => is_whole(&repo, &head, "held at the end"),
            true => {
                assert_eq!(repo.git(&["status", "--porcelain"]), "");
                assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
                assert_eq!(under_way(&repo.root), None);
            }
        }
    }
}

#[test]
fn an_editor_that_looks_at_the_repository_leaves_no_half_of_a_merge() {
    for refuses in [false, true] {
        for _ in 0..4 {
            let repo = plain();
            for number in 0..300 {
                repo.write(&format!("loose-{number}"), "x");
            }
            let head = repo.git(&["rev-parse", "HEAD"]);
            repo.hook("commit-msg", if refuses { "exit 1" } else { "exit 0" });
            let stop = Arc::new(AtomicBool::new(false));
            let ended = thread::scope(|scope| {
                scope.spawn(|| {
                    while !stop.load(Ordering::SeqCst) {
                        let _ = try_git(&repo.root, &["status", "--porcelain"]);
                        thread::sleep(Duration::from_millis(5));
                    }
                });
                let ended = bring_in(&repo.root);
                stop.store(true, Ordering::SeqCst);
                ended
            });
            assert!(!matches!(ended, Err(GitError::PartlyThere(_))), "{ended:?}");
            assert!(
                !matches!(ended, Err(GitError::LeftStanding(_))),
                "{ended:?}"
            );
            let has_moved = repo.git(&["rev-parse", "HEAD"]) != head;
            assert_eq!(has_moved, ended.is_ok(), "{ended:?}");
            assert_eq!(repo.git(&["status", "--porcelain", "-uno"]), "");
        }
    }
}

#[test]
fn files_put_back_between_the_index_and_the_branch_stop_the_merge() {
    for hooks in [false, true] {
        let repo = plain();
        let head = repo.git(&["rev-parse", "HEAD"]);
        let once = repo.base.join("once");
        if hooks {
            repo.hook("commit-msg", "exit 0");
        }
        let once_only = format!("test -e '{0}' && exit 0", once.display());
        let has_come = "test \"$(git show :new.txt 2>/dev/null)\" = new || exit 0";
        let puts_back = format!("git restore --source={head} --staged --worktree -- .");
        let does = format!(
            "{once_only}\n{has_come}\ntouch '{}'\n{puts_back}",
            once.display()
        );
        repo.hook("post-index-change", &does);
        let ended = bring_in(&repo.root);
        assert!(once.exists(), "{ended:?}");
        assert!(
            matches!(ended, Err(GitError::Disturbed)),
            "{hooks}: {ended:?}"
        );
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), head, "{hooks}");
        assert_eq!(repo.git(&["status", "--porcelain"]), "", "{hooks}");
        assert_eq!(under_way(&repo.root), None, "{hooks}");
        assert!(!repo.path(".git/index.lock").exists(), "{hooks}");
    }
}

#[test]
fn the_index_is_held_while_the_branch_moves() {
    let repo = plain();
    let told = repo.base.join("told");
    let does = format!(
        "test \"$1\" = prepared && exit 0\nwhile read -r old new ref; do test \"$ref\" = refs/heads/main && {{ test -e .git/index.lock && echo held || echo free; }} >> '{0}'; done\nexit 0",
        told.display()
    );
    repo.hook("reference-transaction", &does);
    let moves = repo.git(&["rev-parse", "HEAD"]);
    let gate = repo.path(".git/usta/hooks/reference-transaction");
    bring_in(&repo.root).unwrap();
    is_whole(&repo, &moves, "with a hook of the project on the refs");
    assert_eq!(
        fs::read_to_string(&told).unwrap(),
        "free\n",
        "let go before"
    );

    let merge = repo.git(&["rev-parse", "HEAD"]);
    let state = repo.path(".git/usta/gate");
    let asks = |stage: &str| {
        let line = format!("{moves} {merge} refs/heads/main\n");
        let given = repo.base.join("line");
        fs::write(&given, line).unwrap();
        let mut gate = Command::new(&gate);
        gate.arg(stage)
            .current_dir(&repo.root)
            .env("USTA_GATE", &state)
            .env("USTA_LOCK", repo.path(".git/index.lock"))
            .env("USTA_HOOKS", repo.base.join("none"))
            .stdin(fs::File::open(given).unwrap());
        gate.status().unwrap().success()
    };
    assert!(asks("prepared"));
    assert!(repo.path(".git/index.lock").exists());
    assert!(
        !try_git(&repo.root, &["add", "-A"]).status.success(),
        "held"
    );
    assert!(asks("committed"));
    assert!(!repo.path(".git/index.lock").exists());
}

#[test]
fn a_signature_that_is_asked_for_is_looked_for() {
    let repo = set(plain(), "merge.verifySignatures", "true");
    let head = repo.git(&["rev-parse", "HEAD"]);
    for hook in [false, true] {
        if hook {
            repo.hook("commit-msg", "exit 0");
        }
        assert!(bring_in(&repo.root).is_err());
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
        assert_eq!(repo.git(&["status", "--porcelain"]), "");
    }
}

#[test]
fn what_follows_a_merge_runs_once_and_sees_it_made() {
    for hook in [false, true] {
        let repo = plain();
        if hook {
            repo.hook("commit-msg", "exit 0");
        }
        let told = repo.base.join("told");
        let does = format!(
            "echo \"$* $(git log -1 --format=%P | wc -w | tr -d ' ')\" >> '{}'",
            told.display()
        );
        repo.hook("post-merge", &does);
        bring_in(&repo.root).unwrap();
        assert_eq!(fs::read_to_string(&told).unwrap(), "0 2\n");
    }
}

#[test]
fn a_lock_of_usta_left_by_a_killed_git_goes_with_the_next_merge_and_that_of_others_stays() {
    for is_ours in [true, false] {
        let repo = plain();
        let state = repo.path(".git/usta/gate");
        fs::create_dir_all(&state).unwrap();
        fs::write(state.join("mark"), "held by Usta\n").unwrap();
        let lock = repo.path(".git/index.lock");
        match is_ours {
            true => fs::hard_link(state.join("mark"), &lock).unwrap(),
            false => fs::write(&lock, "").unwrap(),
        }
        assert_eq!(bring_in(&repo.root).is_ok(), is_ours);
        assert_eq!(lock.exists(), !is_ours);
    }
}

#[test]
fn a_mark_that_a_killed_git_left_empty_is_known_as_our_own() {
    for mark in [
        ": > .git/MERGE_HEAD",
        "git rev-parse origin/main > .git/MERGE_HEAD",
    ] {
        let repo = plain();
        let head = repo.git(&["rev-parse", "HEAD"]);
        let does = format!("git reset --quiet --hard\n{mark}\nwhile :; do sleep 0.05; done");
        repo.hook("pre-merge-commit", &does);
        for _ in 0..2 {
            let limit = Limit::of(Duration::from_secs(2));
            let ended = bring_in_within(&repo.root, &limit);
            assert!(
                matches!(ended, Err(GitError::MergeStopped(_))),
                "{mark}: {ended:?}"
            );
            assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
            assert_eq!(under_way(&repo.root), None, "{mark}: {}", mark_of(&repo));
            assert_eq!(repo.git(&["status", "--porcelain"]), "");
        }
    }
}

#[test]
fn the_limit_of_a_merge_ends_by_the_clock_too() {
    let repo = plain();
    repo.hook("pre-merge-commit", "while :; do sleep 0.05; done");
    let limit = Limit::of(Duration::from_secs(1));
    let ended = bring_in_within(&repo.root, &limit);
    assert!(matches!(ended, Err(GitError::MergeStopped(_))), "{ended:?}");
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(under_way(&repo.root), None);
}

#[test]
fn a_merge_somebody_is_just_writing_down_is_not_taken_for_ours() {
    let repo = plain();
    repo.git(&["branch", "side", "HEAD~1"]);
    let side = repo.git(&["rev-parse", "side"]);
    let here = repo.base.join("here");
    let waits = format!("touch '{}'; while :; do sleep 0.05; done", here.display());
    repo.hook("pre-merge-commit", &waits);
    let ended = thread::scope(|scope| {
        scope.spawn(|| {
            wait_for(&here);
            repo.git(&["reset", "--quiet", "--hard"]);
            let mut mark = fs::File::create(repo.path(".git/MERGE_HEAD")).unwrap();
            thread::sleep(Duration::from_secs(1));
            mark.write_all(format!("{side}\n").as_bytes()).unwrap();
        });
        bring_in(&repo.root)
    });
    assert!(ended.is_err(), "{ended:?}");
    assert_eq!(
        repo.read(".git/MERGE_HEAD"),
        format!("{side}\n"),
        "{ended:?}"
    );
}

#[test]
fn a_mark_of_somebody_that_usta_had_no_time_to_give_back_is_given_back() {
    let repo = plain();
    let side = repo.git(&["rev-parse", "HEAD~1"]);
    let mark = format!("{side}\n");
    write(&repo.root, ".git/MERGE_HEAD.usta", mark.as_bytes());
    let ended = bring_in(&repo.root);
    assert!(
        matches!(ended, Err(GitError::Unfinished(Halfway::Merge))),
        "{ended:?}"
    );
    assert_eq!(repo.read(".git/MERGE_HEAD"), mark);
    assert!(!repo.path(".git/MERGE_HEAD.usta").exists());
}

#[test]
fn a_check_that_refuses_writes_nothing_over_the_merge_of_somebody_else() {
    for hook in CHECKS {
        for _ in 0..6 {
            let repo = plain();
            let his = repo.git(&["rev-parse", "HEAD~1"]);
            repo.hook(hook, &format!("echo {his} > .git/MERGE_HEAD\nexit 1"));
            let ended = bring_in(&repo.root);
            assert!(
                matches!(ended, Err(GitError::Unfinished(Halfway::Merge))),
                "{hook}: {ended:?}"
            );
            assert_eq!(repo.read(".git/MERGE_HEAD"), format!("{his}\n"), "{hook}");
        }
    }
}

#[test]
fn a_merge_is_not_stopped_while_git_writes_its_files() {
    let repo = plain();
    repo.git(&["config", "filter.slow.smudge", "cat; sleep 3"]);
    write(&repo.root, ".git/info/attributes", b"new.txt filter=slow\n");
    repo.hook("pre-merge-commit", "while :; do sleep 0.05; done");
    let ended = bring_in_within(&repo.root, &Limit::of(Duration::from_secs(1)));
    assert!(matches!(ended, Err(GitError::MergeStopped(_))), "{ended:?}");
    assert_eq!(
        repo.git(&["status", "--porcelain"]),
        "",
        "no half of a merge"
    );
    assert_eq!(under_way(&repo.root), None);
}

#[test]
fn a_reset_made_by_the_check_itself_is_not_taken_for_the_merge() {
    let repo = plain();
    let head = repo.git(&["rev-parse", "HEAD"]);
    let unseen = "touch .git/index.lock\ncp .git/index .git/other\n\
                  GIT_INDEX_FILE=.git/other git reset --quiet --hard\n\
                  mv .git/other .git/index\nrm .git/index.lock";
    repo.hook("pre-merge-commit", &format!("{unseen}\nsleep 1"));
    let begun = Instant::now();
    let ended = bring_in_within(&repo.root, &Limit::of(Duration::from_secs(20)));
    let log = repo.read(".git/logs/HEAD");
    let last = log.lines().last().unwrap();
    assert!(
        last.ends_with("merge refs/remotes/origin/main: updating HEAD"),
        "{last}"
    );
    assert!(matches!(ended, Err(GitError::Disturbed)), "{ended:?}");
    assert!(begun.elapsed() < Duration::from_secs(15));
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}
