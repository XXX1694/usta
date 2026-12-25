use std::fs;

use crate::support;
use crate::support::Repo;
use ade_git::{FileDiff, GitError, changes, discard_every, discard_file, restore, revert_hunk};

fn diff_of(repo: &Repo, path: &str) -> FileDiff {
    changes(&repo.root)
        .unwrap()
        .into_iter()
        .find(|file| file.path == path)
        .unwrap()
}

fn story(repo: &Repo) -> (String, String) {
    let original = support::lines(30);
    repo.write("story.txt", &original);
    repo.commit_all("story");
    let edited = support::replace_line(&original, 4, "line four");
    let edited = support::replace_line(&edited, 22, "line twenty-two");
    repo.write("story.txt", &edited);
    (original, edited)
}

fn status(repo: &Repo) -> String {
    repo.git(&["status", "--porcelain"])
}

#[test]
fn a_reverted_hunk_comes_back_staged_as_it_was() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.git(&["add", "story.txt"]);
    let before = status(&repo);
    let reverted = revert_hunk(&repo.root, &diff_of(&repo, "story.txt"), 0).unwrap();

    restore(&repo.root, &reverted).unwrap();

    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(status(&repo), before);
}

#[test]
fn a_discarded_edit_and_a_discarded_new_file_come_back() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.write("new.txt", "fresh\n");
    repo.write("staged.txt", "kept\n");
    repo.git(&["add", "staged.txt"]);
    let before = status(&repo);

    let taken: Vec<_> = ["story.txt", "new.txt", "staged.txt"]
        .into_iter()
        .map(|path| discard_file(&repo.root, &diff_of(&repo, path)).unwrap())
        .collect();
    for reverted in &taken {
        restore(&repo.root, reverted).unwrap();
    }

    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(repo.read("new.txt"), "fresh\n");
    assert_eq!(repo.read("staged.txt"), "kept\n");
    assert_eq!(status(&repo), before);
}

#[test]
fn everything_discarded_at_once_comes_back_at_once() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.write("new.txt", "fresh\n");
    repo.write("staged.txt", "kept\n");
    repo.git(&["add", "staged.txt"]);
    let before = status(&repo);

    let files = changes(&repo.root).unwrap();
    let taken = discard_every(&repo.root, &files).unwrap();
    assert!(changes(&repo.root).unwrap().is_empty());
    restore(&repo.root, &taken).unwrap();

    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(repo.read("new.txt"), "fresh\n");
    assert_eq!(repo.read("staged.txt"), "kept\n");
    assert_eq!(status(&repo), before);
}

#[test]
fn a_file_that_changed_meanwhile_stops_the_whole_discard() {
    let repo = Repo::new();
    let (_, edited) = story(&repo);
    repo.write("zebra.txt", "fresh\n");
    let files = changes(&repo.root).unwrap();
    repo.write("zebra.txt", "written since\n");

    let taken = discard_every(&repo.root, &files);

    assert!(matches!(taken, Err(GitError::Stale)));
    assert_eq!(repo.read("story.txt"), edited);
    assert_eq!(repo.read("zebra.txt"), "written since\n");
}

#[test]
fn an_undo_that_no_longer_fits_changes_nothing() {
    let repo = Repo::new();
    story(&repo);
    repo.write("new.txt", "fresh\n");
    let hunk = revert_hunk(&repo.root, &diff_of(&repo, "story.txt"), 0).unwrap();
    let file = discard_file(&repo.root, &diff_of(&repo, "new.txt")).unwrap();
    let moved_on = support::replace_line(&repo.read("story.txt"), 4, "written since");
    repo.write("story.txt", &moved_on);
    repo.write("new.txt", "written since\n");

    assert!(matches!(restore(&repo.root, &hunk), Err(GitError::Stale)));
    assert!(matches!(restore(&repo.root, &file), Err(GitError::Stale)));

    assert_eq!(repo.read("story.txt"), moved_on);
    assert_eq!(repo.read("new.txt"), "written since\n");

    fs::remove_file(&hunk.backup).unwrap();
    assert!(restore(&repo.root, &hunk).is_err());
}
