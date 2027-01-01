use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::*;
use crate::halfway::{Halfway, under_way};
use crate::run::isolate;

fn made() -> tempfile::TempDir {
    isolate();
    let folder = tempfile::tempdir().unwrap();
    let git = Git::at(folder.path());
    git.run(&["init", "--quiet"]).unwrap();
    commits(folder.path(), "README.md", "# Base\n");
    git.run(&["branch", "side"]).unwrap();
    folder
}

fn commits(root: &Path, file: &str, text: &str) {
    let git = Git::at(root);
    fs::write(root.join(file), text).unwrap();
    git.run(&["add", "-A"]).unwrap();
    git.run(&["commit", "--quiet", "-m", file]).unwrap();
}

fn on_the_side(root: &Path, file: &str, text: &str) {
    let git = Git::at(root);
    git.run(&["checkout", "--quiet", "side"]).unwrap();
    commits(root, file, text);
    git.run(&["checkout", "--quiet", "main"]).unwrap();
}

fn without_foresight(root: &Path) -> Result<Joined, GitError> {
    join_foreseen(root, &[], "side", &Limit::of(LIMIT), Foresight::Unknown)
}

#[test]
fn an_older_git_takes_a_conflict_back() {
    let folder = made();
    let root = folder.path();
    on_the_side(root, "README.md", "# Theirs\n");
    commits(root, "README.md", "# Mine\n");
    let joined = without_foresight(root).unwrap();
    assert_eq!(joined, Joined::Conflicts(vec!["README.md".to_owned()]));
    assert_eq!(under_way(root), None);
    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "# Mine\n"
    );
}

#[test]
fn an_older_git_leaves_what_it_cannot_prove() {
    let folder = made();
    let root = folder.path();
    on_the_side(root, "theirs.txt", "theirs\n");
    commits(root, "mine.txt", "mine\n");
    let hook = root.join(".git/hooks/commit-msg");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    let left = without_foresight(root);
    assert!(matches!(left, Err(GitError::LeftStanding(_))), "{left:?}");
    assert_eq!(under_way(root), Some(Halfway::Merge));
    assert!(root.join("theirs.txt").exists());
}

#[test]
fn a_merge_begun_anew_after_a_reset_is_not_taken_back() {
    let folder = made();
    let root = folder.path();
    on_the_side(root, "theirs.txt", "theirs\n");
    commits(root, "mine.txt", "mine\n");
    let git = Git::at(root);
    let log_began_at = fs::metadata(root.join(".git/logs/HEAD")).unwrap().len();
    let begins = ["merge", "--no-commit", "--no-ff", "--quiet", "side"];
    git.run(&begins).unwrap();
    let merged = git.text(&["write-tree"]).unwrap();
    let head = git.text(&["rev-parse", "HEAD"]).unwrap();
    let theirs = git.text(&["rev-parse", "side"]).unwrap();
    git.run(&["reset", "--quiet", "--hard"]).unwrap();
    git.run(&begins).unwrap();
    let takes_back = |since| {
        let sides = (merged.as_str(), head.as_str());
        back::takes_back(&git, sides, Some(&theirs), "theirs.txt\n", since).unwrap()
    };
    assert!(!takes_back(Some(log_began_at)), "somebody reset it since");
    assert_eq!(under_way(root), Some(Halfway::Merge));
    assert!(root.join("theirs.txt").exists());
    assert!(takes_back(None), "only the reset tells the two apart");
    assert_eq!(under_way(root), None);
    assert!(!root.join("theirs.txt").exists());
}
