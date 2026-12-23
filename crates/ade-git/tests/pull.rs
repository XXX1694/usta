#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use ade_git::{
    Brought, GitError, Snag, begin, bring_in, commit, has_commits, push, snag, snapshot,
};
use support::{Repo, git};

fn colleague(repo: &Repo, file: &str, text: &str) -> PathBuf {
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    git(
        &repo.base,
        &[
            "clone",
            "--quiet",
            origin.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    fs::write(other.join(file), text).unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    other
}

fn hook(repo: &Repo, name: &str, body: &str) {
    let path = repo.path(".git/hooks").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn a_push_behind_the_server_goes_through_after_its_commits_are_brought_in() {
    let repo = Repo::with_origin();
    colleague(&repo, "theirs.txt", "theirs\n");
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");

    let refused = push(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::Behind);

    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Commits(1));
    assert!(repo.path("theirs.txt").exists());
    push(&repo.root).unwrap();
    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Nothing);
}

#[test]
fn two_sides_of_one_line_change_nothing_and_are_named() {
    let repo = Repo::with_origin();
    colleague(&repo, "README.md", "# Theirs\n");
    repo.write("README.md", "# Mine\n");
    let mine = repo.commit_all("mine");

    let brought = bring_in(&repo.root).unwrap();

    assert_eq!(brought, Brought::Conflicts(vec!["README.md".to_owned()]));
    assert_eq!(repo.git(&["rev-parse", "--short=7", "HEAD"]), mine);
    assert!(snapshot(&repo.root).unwrap().is_clean());
    assert_eq!(
        fs::read_to_string(repo.path("README.md")).unwrap(),
        "# Mine\n"
    );
}

#[test]
fn edits_nobody_committed_are_never_overwritten() {
    let repo = Repo::with_origin();
    colleague(&repo, "README.md", "# Theirs\n");
    repo.write("README.md", "# Not committed\n");

    let refused = bring_in(&repo.root).unwrap_err();

    assert_eq!(snag(&refused, &repo.root), Snag::EditsInTheWay);
    assert_eq!(
        fs::read_to_string(repo.path("README.md")).unwrap(),
        "# Not committed\n"
    );
}

#[test]
fn a_check_of_the_project_is_told_apart_from_the_server() {
    let repo = Repo::with_origin();
    repo.write("mine.txt", "mine\n");
    hook(&repo, "pre-commit", "echo 'lint: 3 problems' >&2\nexit 1");
    let refused = commit(&repo.root, "Mine").unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::CommitCheck);

    fs::remove_file(repo.path(".git/hooks/pre-commit")).unwrap();
    commit(&repo.root, "Mine").unwrap();
    hook(&repo, "pre-push", "echo 'tests failed' >&2\nexit 1");
    let refused = push(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::PushCheck);
}

#[test]
fn a_server_that_is_not_there_is_named() {
    let repo = Repo::new();
    let missing = repo.base.join("missing.git");
    repo.git(&["remote", "add", "origin", missing.to_str().unwrap()]);
    let refused = push(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::NoSuchRepository);
    let lonely = Repo::new();
    assert!(matches!(bring_in(&lonely.root), Err(GitError::NoRemote)));
}

#[test]
fn a_plain_folder_becomes_a_repository_without_its_secrets_and_its_build_output() {
    ade_git::isolate();
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    fs::write(root.join("app.js"), "app\n").unwrap();
    fs::write(root.join(".env"), "KEY=secret\n").unwrap();
    fs::create_dir(root.join("node_modules")).unwrap();
    fs::write(root.join("node_modules/lib.js"), "lib\n").unwrap();

    begin(&root).unwrap();

    assert!(!has_commits(&root));
    let seen = snapshot(&root).unwrap();
    assert_eq!(seen.branch.as_deref(), Some("main"));
    let files: Vec<&str> = seen.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(files, ["app.js"]);
}
