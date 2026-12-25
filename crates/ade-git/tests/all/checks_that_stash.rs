use std::thread;
use std::time::Instant;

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
    assert!(matches!(ended, Err(GitError::Disturbed)), "{ended:?}");
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(under_way(&repo.root), None);
    let hidden = repo.git(&["stash", "show", "--name-only", "stash@{0}"]);
    assert!(
        hidden.contains("new.txt"),
        "what the check hid is there: {hidden}"
    );
}

#[test]
fn somebody_who_takes_the_merge_back_does_not_wait_for_the_check() {
    let repo = behind();
    let here = repo.base.join("here");
    let runs = format!("touch '{}'\nwhile :; do sleep 0.05; done", here.display());
    repo.hook("pre-merge-commit", &runs);
    let begun = Instant::now();
    let ended = thread::scope(|scope| {
        scope.spawn(|| {
            wait_for(&here);
            repo.git(&["reset", "--quiet", "--hard"]);
            repo.write("a.txt", "an hour of work\n");
        });
        bring_in_within(&repo.root, &Limit::of(LONG))
    });
    assert!(matches!(ended, Err(GitError::Disturbed)), "{ended:?}");
    assert!(begun.elapsed() < LONG / 2, "{:?}", begun.elapsed());
    assert_eq!(repo.read("a.txt"), "an hour of work\n");
}

#[test]
fn files_put_back_without_a_word_in_the_log_are_seen_too() {
    let repo = behind();
    let here = repo.base.join("here");
    let runs = format!("touch '{}'\nwhile :; do sleep 0.05; done", here.display());
    repo.hook("pre-merge-commit", &runs);
    let head = repo.git(&["rev-parse", "HEAD"]);
    let begun = Instant::now();
    let ended = thread::scope(|scope| {
        scope.spawn(|| {
            wait_for(&here);
            repo.git(&["read-tree", "-m", "-u", "HEAD"]);
            repo.write("a.txt", "an hour of work\n");
        });
        bring_in_within(&repo.root, &Limit::of(LONG))
    });
    assert!(matches!(ended, Err(GitError::Disturbed)), "{ended:?}");
    assert!(begun.elapsed() < LONG / 2, "{:?}", begun.elapsed());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.read("a.txt"), "an hour of work\n");
    assert_eq!(under_way(&repo.root), None);
}
