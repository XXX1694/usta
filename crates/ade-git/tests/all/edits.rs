use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use ade_git::{bring_edits, snapshot};

use crate::support::Repo;

fn told(root: &Path) -> Vec<String> {
    let files = snapshot(root).unwrap().files.into_iter();
    let mut paths: Vec<String> = files.map(|file| file.path).collect();
    paths.sort_unstable();
    paths
}

#[test]
fn a_copy_gets_the_edits_that_nobody_committed() {
    let repo = Repo::new();
    repo.write("src/app.txt", "one\n");
    repo.write("src/old.txt", "old\n");
    repo.commit_all("project");
    let copy = repo.worktree("copy", "apart");
    repo.write("src/app.txt", "two\n");
    repo.write("new/deep/run.sh", "#!/bin/sh\n");
    let script = repo.root.join("new/deep/run.sh");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    fs::remove_file(repo.root.join("src/old.txt")).unwrap();
    let before = told(&repo.root);

    let brought = bring_edits(&repo.root, &copy).unwrap();
    assert!(brought.first_failure.is_none());
    assert_eq!(brought.files, 3);
    let text = |path: &str| fs::read_to_string(copy.join(path));
    assert_eq!(text("src/app.txt").unwrap(), "two\n");
    assert!(text("src/old.txt").is_err());
    let mode = fs::metadata(copy.join("new/deep/run.sh")).unwrap();
    assert_eq!(mode.permissions().mode() & 0o111, 0o111);
    assert_eq!(told(&repo.root), before, "the first folder is as it was");
    assert_eq!(told(&copy), before);
}

#[test]
fn a_copy_of_another_commit_or_with_work_of_its_own_gets_nothing() {
    let repo = Repo::new();
    repo.write("app.txt", "one\n");
    repo.commit_all("project");
    let copy = repo.worktree("copy", "apart");
    repo.write("app.txt", "two\n");
    fs::write(copy.join("mine.txt"), "mine\n").unwrap();
    assert_eq!(bring_edits(&repo.root, &copy).unwrap().files, 0);
    fs::remove_file(copy.join("mine.txt")).unwrap();
    repo.commit_all("two");
    repo.write("app.txt", "three\n");
    assert_eq!(bring_edits(&repo.root, &copy).unwrap().files, 0);
    assert_eq!(fs::read_to_string(copy.join("app.txt")).unwrap(), "one\n");
}

#[test]
fn a_file_that_does_not_go_is_not_counted_and_the_others_go_along() {
    let repo = Repo::new();
    let files = ["a.txt", "locked/b.txt", "z.txt"];
    for name in files {
        repo.write(name, "one\n");
    }
    repo.commit_all("project");
    let copy = repo.worktree("copy", "apart");
    for name in files {
        repo.write(name, "two, and longer\n");
    }
    let allow = |mode: u32| {
        let locked = copy.join("locked");
        fs::set_permissions(locked, fs::Permissions::from_mode(mode)).unwrap();
    };
    allow(0o555);
    let brought = bring_edits(&repo.root, &copy);
    allow(0o755);
    let brought = brought.unwrap();
    assert_eq!(
        brought.files, 2,
        "what came is counted, what did not is not"
    );
    assert!(brought.first_failure.is_some());
    let text = |path: &str| fs::read_to_string(copy.join(path)).unwrap();
    assert_eq!(text("a.txt"), "two, and longer\n");
    assert_eq!(text("locked/b.txt"), "one\n", "it is as it was committed");
    assert_eq!(text("z.txt"), "two, and longer\n", "the one after it came");
    assert_eq!(fs::read_dir(copy.join("locked")).unwrap().count(), 1);
}
