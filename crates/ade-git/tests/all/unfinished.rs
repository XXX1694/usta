use std::path::Path;
use std::thread;

use crate::support::{LONG, Repo, git, try_git, wait_for, write};
use ade_git::{Brought, GitError, Halfway, Limit, bring_in, bring_in_within};

fn a_colleague_pushes(repo: &Repo, file: &str, text: &str) {
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    let (origin, place) = (origin.to_str().unwrap(), other.to_str().unwrap());
    if !other.exists() {
        git(&repo.base, &["clone", "--quiet", origin, place]);
    }
    write(&other, file, text.as_bytes());
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
}

fn state(root: &Path) -> (String, String, String) {
    (
        git(root, &["status", "--porcelain"]),
        git(root, &["rev-parse", "HEAD"]),
        std::fs::read_to_string(root.join("README.md")).unwrap(),
    )
}

fn a_merge_begins(repo: &Repo) {
    a_colleague_pushes(repo, "README.md", "# Theirs\n");
    repo.write("README.md", "# Mine\n");
    repo.write("notes.txt", "one\n");
    repo.commit_all("mine");
    repo.git(&["fetch", "--quiet", "origin"]);
    let merge = try_git(&repo.root, &["merge", "--no-edit", "origin/main"]);
    assert!(!merge.status.success());
}

fn stays_as_it_is(repo: &Repo, begun: Halfway) {
    let before = state(&repo.root);
    let refused = bring_in(&repo.root);
    assert!(
        matches!(refused, Err(GitError::Unfinished(found)) if found == begun),
        "{begun}: {refused:?}"
    );
    assert_eq!(state(&repo.root), before, "{begun}");
}

#[test]
fn a_merge_somebody_resolved_is_not_thrown_away() {
    let repo = Repo::with_origin();
    a_merge_begins(&repo);
    repo.write("README.md", "# Mine and theirs\n");
    repo.write("notes.txt", "one\ntwo\n");
    repo.git(&["add", "-A"]);
    stays_as_it_is(&repo, Halfway::Merge);
    assert!(repo.path(".git/MERGE_HEAD").exists());
    assert_eq!(repo.read("notes.txt"), "one\ntwo\n");
}

#[test]
fn a_merge_with_open_conflicts_is_not_thrown_away_either() {
    let repo = Repo::with_origin();
    a_merge_begins(&repo);
    assert!(repo.read("README.md").contains("<<<<<<<"));
    stays_as_it_is(&repo, Halfway::Merge);
    assert!(repo.path(".git/MERGE_HEAD").exists());
}

#[test]
fn nothing_else_that_is_under_way_is_touched() {
    for act in [
        Halfway::Rebase,
        Halfway::CherryPick,
        Halfway::Revert,
        Halfway::Bisect,
    ] {
        let repo = Repo::with_origin();
        repo.write("README.md", "# Second\n");
        repo.commit_all("second");
        repo.git(&["branch", "aside", "HEAD~1"]);
        repo.write("README.md", "# Third\n");
        repo.commit_all("third");
        repo.git(&["checkout", "--quiet", "aside"]);
        repo.write("README.md", "# Aside\n");
        repo.commit_all("aside");
        repo.git(&["push", "--quiet", "origin", "aside"]);
        repo.git(&["checkout", "--quiet", "main"]);
        a_colleague_pushes(&repo, "theirs.txt", "theirs\n");
        let begin: &[&str] = match act {
            Halfway::Rebase => &["rebase", "aside"],
            Halfway::CherryPick => &["cherry-pick", "aside"],
            Halfway::Revert => &["revert", "--no-edit", "HEAD~1"],
            _ => &["bisect", "start"],
        };
        try_git(&repo.root, begin);
        stays_as_it_is(&repo, act);
        assert!(!repo.path("theirs.txt").exists(), "{act}");
    }
}

fn stopped_once_its_hook_runs(repo: &Repo, hook: &str) -> Result<Brought, GitError> {
    let sign = repo.base.join("started");
    repo.hook(hook, &format!("touch '{}'\nsleep 60", sign.display()));
    let limit = Limit::of(LONG);
    thread::scope(|scope| {
        let brings = scope.spawn(|| bring_in_within(&repo.root, &limit));
        wait_for(&sign);
        limit.end();
        brings.join().unwrap()
    })
}

#[test]
fn a_merge_that_hangs_is_stopped_and_leaves_no_trace() {
    for hook in ["pre-merge-commit", "commit-msg"] {
        let repo = Repo::with_origin();
        a_colleague_pushes(&repo, "README.md", "# Theirs\n");
        repo.write("notes.txt", "one\n");
        repo.write("draft.txt", "one\n");
        repo.commit_all("mine");
        repo.write("draft.txt", "not committed\n");
        let before = state(&repo.root);

        let stopped = stopped_once_its_hook_runs(&repo, hook);

        assert!(
            matches!(stopped, Err(GitError::MergeStopped(_))),
            "{hook}: {stopped:?}"
        );
        assert_eq!(state(&repo.root), before, "{hook}");
        assert_eq!(repo.read("draft.txt"), "not committed\n");
        assert!(!repo.path(".git/MERGE_HEAD").exists(), "{hook}");
    }
}

#[test]
fn a_merge_that_is_done_counts_although_what_follows_it_hangs() {
    let repo = Repo::with_origin();
    a_colleague_pushes(&repo, "README.md", "# Theirs\n");
    repo.write("notes.txt", "one\n");
    repo.commit_all("mine");
    let brought = stopped_once_its_hook_runs(&repo, "post-merge").unwrap();
    assert_eq!(brought, Brought::Commits(1));
    assert_eq!(repo.read("README.md"), "# Theirs\n");
    assert!(state(&repo.root).0.is_empty());
}

#[test]
fn a_merge_that_a_check_refuses_is_taken_back() {
    let repo = Repo::with_origin();
    a_colleague_pushes(&repo, "README.md", "# Theirs\n");
    repo.write("notes.txt", "one\n");
    repo.commit_all("mine");
    repo.hook("pre-merge-commit", "echo no >&2; exit 1");
    let before = state(&repo.root);
    assert!(bring_in(&repo.root).is_err());
    assert_eq!(state(&repo.root), before);
    assert!(!repo.path(".git/MERGE_HEAD").exists());
}
