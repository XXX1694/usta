#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;

use ade_git::{ChangeKind, GitError, commit, exclude, snapshot, stage, unstage};
use support::Repo;

fn states(repo: &Repo) -> Vec<(String, Option<ChangeKind>, Option<ChangeKind>)> {
    snapshot(&repo.root)
        .unwrap()
        .files
        .into_iter()
        .map(|file| (file.path, file.staged, file.unstaged))
        .collect()
}

fn entry(
    path: &str,
    staged: Option<ChangeKind>,
    unstaged: Option<ChangeKind>,
) -> (String, Option<ChangeKind>, Option<ChangeKind>) {
    (path.to_owned(), staged, unstaged)
}

#[test]
fn staging_and_unstaging_move_a_change_in_and_out_of_the_index() {
    let repo = Repo::new();
    repo.write("kept.txt", "old\n");
    repo.write("gone.txt", "old\n");
    repo.commit_all("files");
    repo.write("kept.txt", "new\n");
    fs::remove_file(repo.path("gone.txt")).unwrap();
    repo.write("with space [1].txt", "fresh\n");

    stage(&repo.root, "kept.txt").unwrap();
    stage(&repo.root, "gone.txt").unwrap();
    stage(&repo.root, "with space [1].txt").unwrap();

    assert_eq!(
        states(&repo),
        [
            entry("gone.txt", Some(ChangeKind::Deleted), None),
            entry("kept.txt", Some(ChangeKind::Modified), None),
            entry("with space [1].txt", Some(ChangeKind::Added), None),
        ]
    );

    unstage(&repo.root, "kept.txt").unwrap();
    unstage(&repo.root, "gone.txt").unwrap();
    unstage(&repo.root, "with space [1].txt").unwrap();

    assert_eq!(
        states(&repo),
        [
            entry("gone.txt", None, Some(ChangeKind::Deleted)),
            entry("kept.txt", None, Some(ChangeKind::Modified)),
            entry("with space [1].txt", None, Some(ChangeKind::Untracked)),
        ]
    );
    assert_eq!(repo.read("kept.txt"), "new\n");
}

#[test]
fn unstaging_works_before_the_first_commit() {
    let repo = Repo::empty();
    repo.write("first.txt", "hello\n");
    stage(&repo.root, "first.txt").unwrap();
    assert_eq!(
        states(&repo),
        [entry("first.txt", Some(ChangeKind::Added), None)]
    );

    unstage(&repo.root, "first.txt").unwrap();

    assert_eq!(
        states(&repo),
        [entry("first.txt", None, Some(ChangeKind::Untracked))]
    );
    assert_eq!(repo.read("first.txt"), "hello\n");
}

#[test]
fn paths_outside_the_repository_are_refused() {
    let repo = Repo::new();

    for path in ["../escape.txt", "/etc/hosts", ".git/config", ""] {
        assert!(matches!(
            stage(&repo.root, path),
            Err(GitError::InvalidPath(_))
        ));
        assert!(matches!(
            unstage(&repo.root, path),
            Err(GitError::InvalidPath(_))
        ));
    }
}

#[test]
fn a_commit_takes_only_what_is_staged() {
    let repo = Repo::new();
    repo.write("a.txt", "a\n");
    repo.write("b.txt", "b\n");
    repo.commit_all("files");
    repo.write("a.txt", "a changed\n");
    repo.write("b.txt", "b changed\n");
    stage(&repo.root, "a.txt").unwrap();

    let id = commit(&repo.root, "Change a\n\nOnly the staged file.").unwrap();

    assert_eq!(id, repo.git(&["rev-parse", "--short=7", "HEAD"]));
    assert_eq!(id.len(), 7);
    assert_eq!(
        repo.git(&["show", "--format=%s|%an|%ae", "--name-only", "HEAD"]),
        "Change a|Usta|usta@example.invalid\n\na.txt"
    );
    assert_eq!(
        repo.git(&["log", "-1", "--format=%b"]),
        "Only the staged file."
    );
    assert_eq!(
        states(&repo),
        [entry("b.txt", None, Some(ChangeKind::Modified))]
    );
}

#[test]
fn a_commit_with_nothing_staged_takes_everything() {
    let repo = Repo::new();
    repo.write("tracked.txt", "one\n");
    repo.commit_all("tracked");
    repo.write("tracked.txt", "two\n");
    repo.write("brand/new.txt", "new\n");
    fs::remove_file(repo.path("README.md")).unwrap();

    let id = commit(&repo.root, "Everything at once").unwrap();

    assert_eq!(id, repo.git(&["rev-parse", "--short=7", "HEAD"]));
    assert!(snapshot(&repo.root).unwrap().is_clean());
    let mut touched: Vec<_> = repo
        .git(&["show", "--format=", "--name-status", "HEAD"])
        .lines()
        .map(str::to_owned)
        .collect();
    touched.sort();
    assert_eq!(
        touched,
        ["A\tbrand/new.txt", "D\tREADME.md", "M\ttracked.txt"]
    );
}

#[test]
fn the_first_commit_of_a_repository_works() {
    let repo = Repo::empty();
    repo.write("first.txt", "hello\n");

    let id = commit(&repo.root, "First").unwrap();

    assert_eq!(snapshot(&repo.root).unwrap().head, Some(id));
}

#[test]
fn empty_messages_and_empty_commits_are_refused() {
    let repo = Repo::new();
    let before = repo.git(&["rev-parse", "HEAD"]);

    assert!(matches!(
        commit(&repo.root, "Nothing changed"),
        Err(GitError::NothingToCommit)
    ));
    repo.write("pending.txt", "pending\n");
    assert!(matches!(
        commit(&repo.root, "  \n\t"),
        Err(GitError::EmptyMessage)
    ));

    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(
        states(&repo),
        [entry("pending.txt", None, Some(ChangeKind::Untracked))]
    );
}

#[test]
fn an_excluded_pattern_is_written_once_and_seen_by_linked_worktrees() {
    let repo = Repo::new();
    let linked = repo.worktree("linked", "feature");
    let file = repo.path(".git/info/exclude");
    let before = fs::read_to_string(&file).unwrap_or_default();
    repo.write("scratch/note.txt", "note\n");
    support::write(&linked, "scratch/note.txt", b"note\n");
    assert!(!snapshot(&linked).unwrap().is_clean());

    assert!(exclude(&linked, "scratch/").unwrap());
    assert!(!exclude(&linked, "scratch/").unwrap());
    assert!(!exclude(&repo.root, "scratch/").unwrap());

    let after = fs::read_to_string(&file).unwrap();
    assert!(after.starts_with(&before));
    assert_eq!(after.lines().filter(|line| *line == "scratch/").count(), 1);
    assert!(after.ends_with("scratch/\n"));
    assert!(snapshot(&linked).unwrap().is_clean());
    assert!(snapshot(&repo.root).unwrap().is_clean());
}

#[test]
fn a_pattern_git_already_ignores_is_not_written() {
    let repo = Repo::new();
    repo.write(".gitignore", "*.log\nbuild/\n");
    repo.commit_all("ignore rules");
    let file = repo.path(".git/info/exclude");
    fs::remove_file(&file).ok();

    assert!(!exclude(&repo.root, "build/").unwrap());
    assert!(!exclude(&repo.root, "debug.log").unwrap());
    assert!(!file.exists());

    assert!(exclude(&repo.root, ".usta/").unwrap());
    assert_eq!(fs::read_to_string(&file).unwrap(), ".usta/\n");
    assert!(matches!(
        exclude(&repo.root, "  "),
        Err(GitError::InvalidPath(_))
    ));
}
