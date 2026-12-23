#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;

use ade_git::{
    ChangeKind, FileStatus, ahead_of, default_branch, free_branch, is_repository, snapshot,
};
use support::Repo;

fn status(path: &str, staged: Option<ChangeKind>, unstaged: Option<ChangeKind>) -> FileStatus {
    FileStatus {
        path: path.to_owned(),
        old_path: None,
        staged,
        unstaged,
    }
}

#[test]
fn a_clean_repository_reports_its_branch_and_commit() {
    let repo = Repo::new();

    let seen = snapshot(&repo.root).unwrap();

    assert!(seen.is_clean());
    assert!(!seen.has_conflicts());
    assert_eq!(seen.root, repo.root);
    assert_eq!(seen.branch.as_deref(), Some("main"));
    assert_eq!(
        seen.head,
        Some(repo.git(&["rev-parse", "--short=7", "HEAD"]))
    );
    assert_eq!(seen.upstream, None);
    assert_eq!((seen.ahead, seen.behind), (0, 0));
}

#[test]
fn staged_unstaged_untracked_and_deleted_files_are_told_apart() {
    let repo = Repo::new();
    for name in ["edited", "indexed", "both", "gone", "removed"] {
        repo.write(&format!("{name}.txt"), "one\ntwo\n");
    }
    repo.commit_all("files");

    repo.write("edited.txt", "one\nchanged\n");
    repo.write("indexed.txt", "one\nchanged\n");
    repo.git(&["add", "indexed.txt"]);
    repo.write("both.txt", "first\n");
    repo.git(&["add", "both.txt"]);
    repo.write("both.txt", "second\n");
    fs::remove_file(repo.path("gone.txt")).unwrap();
    repo.git(&["rm", "--quiet", "removed.txt"]);
    repo.write("fresh.txt", "new\n");
    repo.git(&["add", "fresh.txt"]);
    repo.write("notes/a.txt", "a\n");
    repo.write("notes/b.txt", "b\n");

    let seen = snapshot(&repo.root).unwrap();

    use ChangeKind::{Added, Deleted, Modified, Untracked};
    assert_eq!(
        seen.files,
        [
            status("both.txt", Some(Modified), Some(Modified)),
            status("edited.txt", None, Some(Modified)),
            status("fresh.txt", Some(Added), None),
            status("gone.txt", None, Some(Deleted)),
            status("indexed.txt", Some(Modified), None),
            status("notes/a.txt", None, Some(Untracked)),
            status("notes/b.txt", None, Some(Untracked)),
            status("removed.txt", Some(Deleted), None),
        ]
    );
    assert!(!seen.is_clean());
    assert!(!seen.has_conflicts());
}

#[test]
fn a_staged_rename_keeps_the_old_path() {
    let repo = Repo::new();
    repo.write("before.txt", &support::lines(12));
    repo.commit_all("file");

    repo.git(&["mv", "before.txt", "after.txt"]);

    let seen = snapshot(&repo.root).unwrap();
    assert_eq!(
        seen.files,
        [FileStatus {
            path: "after.txt".to_owned(),
            old_path: Some("before.txt".to_owned()),
            staged: Some(ChangeKind::Renamed),
            unstaged: None,
        }]
    );
}

#[test]
fn a_merge_conflict_is_reported_as_conflicted() {
    let repo = Repo::new();
    repo.write("shared.txt", "base\n");
    repo.commit_all("base");
    repo.git(&["switch", "--quiet", "-c", "other"]);
    repo.write("shared.txt", "theirs\n");
    repo.commit_all("theirs");
    repo.git(&["switch", "--quiet", "main"]);
    repo.write("shared.txt", "ours\n");
    repo.commit_all("ours");
    let merge = support::try_git(&repo.root, &["merge", "--no-edit", "other"]);
    assert!(!merge.status.success());

    let seen = snapshot(&repo.root).unwrap();

    assert!(seen.has_conflicts());
    assert_eq!(
        seen.files,
        [status("shared.txt", None, Some(ChangeKind::Conflicted))]
    );
}

#[test]
fn a_detached_head_has_a_commit_but_no_branch() {
    let repo = Repo::new();
    repo.git(&["checkout", "--quiet", "--detach"]);

    let seen = snapshot(&repo.root).unwrap();

    assert_eq!(seen.branch, None);
    assert_eq!(
        seen.head,
        Some(repo.git(&["rev-parse", "--short=7", "HEAD"]))
    );
}

#[test]
fn an_unborn_head_has_a_branch_but_no_commit() {
    let repo = Repo::empty();
    repo.write("first.txt", "hello\n");

    let seen = snapshot(&repo.root).unwrap();

    assert_eq!(seen.branch.as_deref(), Some("main"));
    assert_eq!(seen.head, None);
    assert_eq!(
        seen.files,
        [status("first.txt", None, Some(ChangeKind::Untracked))]
    );
    assert_eq!(ahead_of(&repo.root, "main").ok(), Some(0));
}

#[test]
fn ahead_and_behind_are_counted_against_the_upstream() {
    let repo = Repo::with_origin();
    let origin = repo.base.join("origin.git");
    let other = repo.base.join("other");
    support::git(
        &repo.base,
        &[
            "clone",
            "--quiet",
            origin.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    support::write(&other, "theirs.txt", b"theirs\n");
    support::git(&other, &["add", "-A"]);
    support::git(&other, &["commit", "--quiet", "-m", "theirs"]);
    support::git(&other, &["push", "--quiet", "origin", "main"]);

    let level = snapshot(&repo.root).unwrap();
    assert_eq!(level.upstream.as_deref(), Some("origin/main"));
    assert_eq!((level.ahead, level.behind), (0, 0));

    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo.write("more.txt", "more\n");
    repo.commit_all("more");
    repo.git(&["fetch", "--quiet"]);

    let seen = snapshot(&repo.root).unwrap();
    assert_eq!(seen.upstream.as_deref(), Some("origin/main"));
    assert_eq!((seen.ahead, seen.behind), (2, 1));
    assert_eq!(ahead_of(&repo.root, "origin/main").unwrap(), 2);
    assert_eq!(ahead_of(&repo.root, "main").unwrap(), 0);
    assert!(ahead_of(&repo.root, "no-such-branch").is_err());
}

#[test]
fn a_linked_worktree_has_its_own_branch_and_status() {
    let repo = Repo::new();
    let linked = repo.worktree("linked", "feature");
    support::write(&linked, "README.md", b"# Changed in the linked worktree\n");
    support::write(&linked, "draft.txt", b"draft\n");

    let seen = snapshot(&linked).unwrap();

    assert_eq!(seen.root, linked);
    assert_eq!(seen.branch.as_deref(), Some("feature"));
    assert_eq!(
        seen.files,
        [
            status("README.md", None, Some(ChangeKind::Modified)),
            status("draft.txt", None, Some(ChangeKind::Untracked)),
        ]
    );
    assert!(snapshot(&repo.root).unwrap().is_clean());
    assert_eq!(
        snapshot(&repo.root).unwrap().branch.as_deref(),
        Some("main")
    );
}

#[test]
fn the_default_branch_comes_from_origin_then_from_well_known_names() {
    let repo = Repo::with_origin();
    assert_eq!(default_branch(&repo.root).unwrap().as_deref(), Some("main"));

    repo.git(&["switch", "--quiet", "-c", "develop"]);
    repo.git(&["push", "--quiet", "--set-upstream", "origin", "develop"]);
    repo.git(&["remote", "set-head", "origin", "develop"]);
    assert_eq!(
        default_branch(&repo.root).unwrap().as_deref(),
        Some("develop")
    );

    let lonely = Repo::new();
    lonely.git(&["branch", "--quiet", "-m", "trunk"]);
    assert_eq!(default_branch(&lonely.root).unwrap(), None);
    lonely.git(&["branch", "--quiet", "master"]);
    assert_eq!(
        default_branch(&lonely.root).unwrap().as_deref(),
        Some("master")
    );
}

#[test]
fn only_folders_inside_a_worktree_are_repositories() {
    let repo = Repo::new();
    repo.write("nested/deep/file.txt", "x\n");
    let plain = tempfile::tempdir().unwrap();

    assert!(is_repository(&repo.root));
    assert!(is_repository(&repo.path("nested/deep")));
    assert!(!is_repository(plain.path()));
    assert!(snapshot(plain.path()).is_err());
    assert_eq!(snapshot(&repo.path("nested/deep")).unwrap().root, repo.root);
}

#[test]
fn a_free_branch_is_one_nobody_has_here_or_on_the_server() {
    let repo = Repo::new();
    let free = || free_branch(&repo.root, "task/dec-24").unwrap();
    assert_eq!(free(), "task/dec-24");
    repo.git(&["branch", "task/dec-24"]);
    assert_eq!(free(), "task/dec-24-2");
    repo.git(&["update-ref", "refs/remotes/origin/task/dec-24-2", "HEAD"]);
    assert_eq!(free(), "task/dec-24-3");
    repo.git(&["branch", "-D", "task/dec-24"]);
    repo.git(&["update-ref", "-d", "refs/remotes/origin/task/dec-24-2"]);
    repo.git(&["branch", "task"]);
    assert_eq!(
        free(),
        "task-dec-24",
        "a branch called task leaves no room below it"
    );
}

#[test]
fn a_name_with_branches_below_it_is_not_free() {
    let repo = Repo::new();
    let free = || free_branch(&repo.root, "task/dec-24").unwrap();
    repo.git(&["branch", "task/dec-24/cart"]);
    assert_eq!(free(), "task/dec-24-2");
    repo.git(&["branch", "task/dec-24-20"]);
    assert_eq!(free(), "task/dec-24-2", "it only begins like this");
    repo.git(&[
        "update-ref",
        "refs/remotes/origin/task/dec-24-2/tax",
        "HEAD",
    ]);
    assert_eq!(free(), "task/dec-24-3");
    repo.git(&["branch", &free()]);
}
