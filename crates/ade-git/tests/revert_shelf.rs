#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::path::PathBuf;

use ade_git::{changes, revert_hunk};
use chrono::{TimeDelta, Utc};
use support::Repo;

fn shelf(repo: &Repo) -> PathBuf {
    let folder = repo.path(".git/usta/reverted");
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn put(repo: &Repo, name: &str) {
    fs::write(shelf(repo).join(name), "patch\n").unwrap();
}

fn stamped(days_ago: i64, number: u32) -> String {
    let at = Utc::now() - TimeDelta::days(days_ago);
    format!("{}-{number}.patch", at.format("%Y%m%dT%H%M%SZ"))
}

fn listed(repo: &Repo) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(shelf(repo))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn revert_one(repo: &Repo) -> PathBuf {
    let original = support::lines(12);
    repo.write("story.txt", &original);
    repo.commit_all("story");
    repo.write(
        "story.txt",
        &support::replace_line(&original, 4, "line four"),
    );
    let file = changes(&repo.root)
        .unwrap()
        .into_iter()
        .find(|file| file.path == "story.txt")
        .unwrap();
    revert_hunk(&repo.root, &file, 0).unwrap().backup
}

#[test]
fn a_revert_removes_patches_older_than_thirty_days_and_keeps_the_rest() {
    let repo = Repo::new();
    let old = stamped(45, 1);
    let recent = stamped(3, 1);
    put(&repo, &old);
    put(&repo, &recent);
    put(&repo, "notes.txt");
    put(&repo, "hand-made.patch");

    let fresh = revert_one(&repo);

    let names = listed(&repo);
    assert!(!names.contains(&old), "{names:?}");
    assert!(names.contains(&recent), "{names:?}");
    assert!(names.contains(&"notes.txt".to_owned()), "{names:?}");
    assert!(names.contains(&"hand-made.patch".to_owned()), "{names:?}");
    assert!(fresh.exists());
}

#[test]
fn a_revert_keeps_at_most_two_hundred_patches_and_drops_the_oldest() {
    let repo = Repo::new();
    let day_ago = (Utc::now() - TimeDelta::days(1))
        .format("%Y%m%dT%H%M%SZ")
        .to_string();
    let named = |number: u32| format!("{day_ago}-{number}.patch");
    for number in 1..=210 {
        put(&repo, &named(number));
    }

    let fresh = revert_one(&repo);

    let names = listed(&repo);
    assert_eq!(names.len(), 200);
    assert!(fresh.exists());
    for number in 1..=11 {
        assert!(!names.contains(&named(number)), "patch {number} should go");
    }
    for number in 12..=210 {
        assert!(names.contains(&named(number)), "patch {number} should stay");
    }
}
