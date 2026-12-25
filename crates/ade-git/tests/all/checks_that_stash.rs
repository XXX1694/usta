use std::thread;
use std::time::Duration;

use ade_git::{Brought, GitError, Limit, bring_in, bring_in_within, under_way};

use crate::support::{LONG, Repo, git, try_git, wait_for, write};

const THEIRS: &str = "refs/remotes/origin/main";
const HIDES_ALL: &str = "git stash push --quiet --include-untracked\nsleep 0.3\n\
                         git stash pop --quiet --index";
const KEEPS_THE_INDEX: &str = "git stash push --quiet --keep-index --include-untracked\nsleep 0.3\n\
                               git reset --hard --quiet && git stash pop --quiet --index";
const LIKE_LINT_STAGED: &str = "backup=$(git stash create)\ngit stash store --quiet $backup\n\
                                sleep 0.2\necho checked >> a.txt\ngit add a.txt\nsleep 0.2\n\
                                git stash drop --quiet";
const CHECKS: [&str; 3] = ["pre-merge-commit", "prepare-commit-msg", "commit-msg"];

fn behind() -> Repo {
    let repo = Repo::with_origin();
    repo.write("a.txt", "one\n");
    repo.write("gone.txt", "gone\n");
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    let (origin, other) = (repo.base.join("origin.git"), repo.base.join("colleague"));
    let ends = [origin.to_str().unwrap(), other.to_str().unwrap()];
    git(&repo.base, &["clone", "--quiet", ends[0], ends[1]]);
    write(&other, "a.txt", b"two\n");
    write(&other, "new.txt", b"new\n");
    git(&other, &["rm", "--quiet", "gone.txt"]);
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo.git(&["fetch", "--quiet", "origin"]);
    repo.git(&["config", "user.name", "Usta"]);
    repo.git(&["config", "user.email", "usta@example.invalid"]);
    repo
}

fn told(repo: &Repo) -> [String; 4] {
    let place = |what: &str| repo.git(&["log", "-1", &format!("--format={what}")]);
    [
        place("%T"),
        place("%P"),
        repo.git(&["status", "--porcelain"]),
        repo.git(&["stash", "list"]),
    ]
}

#[test]
fn a_check_that_hides_the_changes_and_gives_them_back_is_no_disturbance() {
    for hook in CHECKS {
        for does in [HIDES_ALL, KEEPS_THE_INDEX, LIKE_LINT_STAGED] {
            let repo = behind();
            repo.hook(hook, does);
            let head = repo.git(&["rev-parse", "HEAD"]);
            let merged = try_git(&repo.root, &["merge", "--quiet", "--no-edit", THEIRS]);
            let by_git = merged.status.success().then(|| told(&repo));
            try_git(&repo.root, &["merge", "--abort"]);
            repo.git(&["reset", "--quiet", "--hard", &head]);
            try_git(&repo.root, &["stash", "clear"]);
            let ended = bring_in(&repo.root);
            let by_usta = matches!(ended, Ok(Brought::Commits(_))).then(|| told(&repo));
            assert_eq!(by_usta, by_git, "{hook} {does}: {ended:?}");
            let has_to_pass = hook == "pre-merge-commit" || does == LIKE_LINT_STAGED;
            assert_eq!(by_git.is_some(), has_to_pass, "{hook} {does}");
            assert_eq!(under_way(&repo.root), None);
        }
    }
}

#[test]
fn a_check_that_does_not_give_the_changes_back_makes_no_merge() {
    let repo = behind();
    repo.hook(
        "pre-merge-commit",
        "git stash push --quiet --include-untracked",
    );
    let head = repo.git(&["rev-parse", "HEAD"]);
    let ended = bring_in(&repo.root);
    assert!(
        matches!(ended, Err(GitError::DisturbedWhileHidden)),
        "{ended:?}"
    );
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(under_way(&repo.root), None);
    let hidden = repo.git(&["stash", "show", "--name-only", "stash@{0}"]);
    assert!(
        hidden.contains("new.txt"),
        "what the check hid is there: {hidden}"
    );
}

fn takes_back(repo: &Repo, how: &[&str], (does, times): (&str, usize)) {
    let counts = "[ ! -e ../written ] || n=$((n + 1))";
    let tests = format!("n=0; while [ $n -lt {times} ]; do {does}; {counts}; done");
    works_while(repo, how, &tests);
}

fn works_while(repo: &Repo, how: &[&str], tests: &str) {
    let here = repo.base.join("here");
    let hides = "git stash push --quiet --keep-index --include-untracked";
    let gives_back = "git reset --hard --quiet && git stash pop --quiet --index";
    repo.hook(
        "pre-merge-commit",
        &format!("{hides}\ntouch ../here\n{tests}\n{gives_back}"),
    );
    repo.write("work.txt", "started before\n");
    let head = repo.git(&["rev-parse", "HEAD"]);
    let ended = thread::scope(|scope| {
        scope.spawn(|| {
            wait_for(&here);
            thread::sleep(Duration::from_millis(150));
            while !try_git(&repo.root, how).status.success() {
                thread::sleep(Duration::from_millis(5));
            }
            repo.write("a.txt", "an hour of work\n");
            write(&repo.base, "written", b"");
        });
        bring_in_within(&repo.root, &Limit::of(LONG))
    });
    assert!(ended.is_err(), "{how:?}, {tests}: {ended:?}");
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head, "{how:?}");
    assert_eq!(repo.read("a.txt"), "an hour of work\n", "{how:?}, {tests}");
    assert_eq!(under_way(&repo.root), None, "{how:?}");
    let hidden = repo.git(&["stash", "list"]);
    assert_eq!(
        hidden.lines().count(),
        1,
        "what the check hid is there: {hidden}"
    );
}

const SHORT: (&str, usize) = ("sleep 0.05", 40);
const LONG_ENOUGH: (&str, usize) = ("sleep 0.05", 180);
const STAGES: (&str, usize) = ("sleep 0.1; echo $n >>mine.txt; git add mine.txt", 100);
const ASKS: (&str, usize) = ("sleep 0.1; git status --porcelain >/dev/null", 100);
const WRITES_IN_A_ROW: (&str, usize) = ("touch mine.txt; git update-index -q --refresh", 400);
const HEARS_THE_STOP: &str = "sh -c 'trap \"until [ -e ../written ]; do sleep 0.01; done; exit 1\" INT\n\
                              while :; do sleep 0.05; done'";
const RESTORE: [&str; 5] = ["restore", "--staged", "--worktree", "--source=HEAD", "."];
const CHECKOUT: [&str; 4] = ["checkout", "HEAD", "--", "."];
const RESET: [&str; 3] = ["reset", "--quiet", "--hard"];

#[test]
fn work_written_after_a_restore_in_the_middle_of_a_short_check_stays() {
    takes_back(&behind(), &RESTORE, SHORT);
}

#[test]
fn work_written_after_a_restore_in_the_middle_of_a_long_check_stays() {
    takes_back(&behind(), &RESTORE, LONG_ENOUGH);
}

#[test]
fn work_written_after_a_checkout_in_the_middle_of_a_short_check_stays() {
    takes_back(&behind(), &CHECKOUT, SHORT);
}

#[test]
fn work_written_after_a_checkout_in_the_middle_of_a_long_check_stays() {
    takes_back(&behind(), &CHECKOUT, LONG_ENOUGH);
}

#[test]
fn work_written_after_a_reset_in_the_middle_of_a_short_check_stays() {
    takes_back(&behind(), &RESET, SHORT);
}

#[test]
fn work_written_after_a_reset_in_the_middle_of_a_long_check_stays() {
    takes_back(&behind(), &RESET, LONG_ENOUGH);
}

#[test]
fn work_stays_when_the_check_stages_every_file_meanwhile() {
    takes_back(&behind(), &RESTORE, STAGES);
}

#[test]
fn work_stays_when_the_check_asks_for_the_status_meanwhile() {
    takes_back(&behind(), &RESTORE, ASKS);
}

#[test]
fn work_stays_when_the_check_writes_the_index_all_the_time() {
    takes_back(&behind(), &RESTORE, WRITES_IN_A_ROW);
}

#[test]
fn a_part_put_back_is_seen_when_the_check_writes_the_index_all_the_time() {
    takes_back(&behind(), &CHECKOUT, WRITES_IN_A_ROW);
}

#[test]
fn a_check_that_is_stopped_does_not_go_on_to_its_reset() {
    for how in [&RESTORE[..], &CHECKOUT, &RESET] {
        works_while(&behind(), how, HEARS_THE_STOP);
    }
}
