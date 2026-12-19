#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;

use ade_git::{FileDiff, GitError, changes, revert_hunk};
use support::Repo;

fn diff_of(repo: &Repo, path: &str) -> FileDiff {
    changes(&repo.root)
        .unwrap()
        .into_iter()
        .find(|file| file.path == path)
        .unwrap()
}

fn story(repo: &Repo) -> String {
    let original = support::lines(30);
    repo.write("story.txt", &original);
    repo.commit_all("story");
    original
}

fn backups(repo: &Repo) -> usize {
    fs::read_dir(repo.path(".git/usta/reverted")).map_or(0, Iterator::count)
}

#[test]
fn a_staged_hunk_that_is_reverted_does_not_reach_the_next_commit() {
    let repo = Repo::new();
    let original = story(&repo);
    let first = support::replace_line(&original, 4, "line four");
    repo.write("story.txt", &first);
    repo.git(&["add", "story.txt"]);
    let both = support::replace_line(&first, 22, "line twenty-two");
    repo.write("story.txt", &both);
    let file = diff_of(&repo, "story.txt");
    assert_eq!(file.hunks.len(), 2);

    revert_hunk(&repo.root, &file, 0).unwrap();

    let kept = support::replace_line(&original, 22, "line twenty-two");
    assert_eq!(repo.read("story.txt"), kept);
    assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "");
    assert_eq!(repo.git(&["show", ":story.txt"]), original.trim_end());
}

#[test]
fn an_unstaged_hunk_is_reverted_and_the_staged_one_stays_for_the_commit() {
    let repo = Repo::new();
    let original = story(&repo);
    let first = support::replace_line(&original, 4, "line four");
    repo.write("story.txt", &first);
    repo.git(&["add", "story.txt"]);
    let both = support::replace_line(&first, 22, "line twenty-two");
    repo.write("story.txt", &both);
    let file = diff_of(&repo, "story.txt");

    revert_hunk(&repo.root, &file, 1).unwrap();

    assert_eq!(repo.read("story.txt"), first);
    assert_eq!(repo.git(&["show", ":story.txt"]), first.trim_end());
    assert_eq!(repo.git(&["diff", "--name-only"]), "");
}

#[test]
fn a_hunk_staged_in_an_older_form_is_refused_and_nothing_changes() {
    let repo = Repo::new();
    let original = story(&repo);
    let draft = support::replace_line(&original, 4, "line four, first try");
    repo.write("story.txt", &draft);
    repo.git(&["add", "story.txt"]);
    let rewritten = support::replace_line(&original, 4, "line four, second try");
    repo.write("story.txt", &rewritten);
    let file = diff_of(&repo, "story.txt");
    assert_eq!(file.hunks.len(), 1);

    let refused = revert_hunk(&repo.root, &file, 0);

    assert!(matches!(refused, Err(GitError::PartlyStaged(path)) if path == "story.txt"));
    assert_eq!(repo.read("story.txt"), rewritten);
    assert_eq!(repo.git(&["show", ":story.txt"]), draft.trim_end());
    assert_eq!(backups(&repo), 0);
}
