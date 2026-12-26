use std::fs;
use std::path::PathBuf;

use crate::support::{Repo, git, write};
use ade_git::{InTheWay, TakenIn, lags_behind, take_in};

fn pushed_there(repo: &Repo, file: &str, text: &str) {
    let other: PathBuf = repo.base.join("the-server-merges");
    let origin = repo.base.join("origin.git");
    if !other.exists() {
        let (origin, other) = (origin.to_str().unwrap(), other.to_str().unwrap());
        git(&repo.base, &["clone", "--quiet", origin, other]);
    }
    write(&other, file, text.as_bytes());
    git(&other, &["add", "-A", "--force"]);
    git(&other, &["commit", "--quiet", "-m", text]);
    git(&other, &["push", "--quiet", "origin", "main"]);
}

fn merged_there(repo: &Repo, text: &str) {
    pushed_there(repo, "menu.txt", text);
}

fn menu(repo: &Repo) -> Option<String> {
    fs::read_to_string(repo.root.join("menu.txt")).ok()
}

#[test]
fn a_clean_folder_steps_forward_to_what_was_merged() {
    let repo = Repo::with_origin();
    assert_eq!(lags_behind(&repo.root, "main").unwrap(), 0);
    assert_eq!(take_in(&repo.root, "main").unwrap(), TakenIn::Nothing);
    merged_there(&repo, "latte 1350");
    merged_there(&repo, "tea 750");
    assert_eq!(lags_behind(&repo.root, "main").unwrap(), 2);
    assert_eq!(menu(&repo), None, "a look changes nothing");
    assert_eq!(take_in(&repo.root, "main").unwrap(), TakenIn::Commits(2));
    assert_eq!(menu(&repo).as_deref(), Some("tea 750"));
    assert_eq!(lags_behind(&repo.root, "main").unwrap(), 0);
}

#[test]
fn a_folder_with_something_of_its_own_stays_as_it_is_and_says_why() {
    let repo = Repo::with_origin();
    repo.write("own.txt", "one\n");
    repo.commit_all("own");
    git(&repo.root, &["push", "--quiet", "origin", "main"]);
    merged_there(&repo, "latte 1350");

    repo.write("own.txt", "two\n");
    let not = |why| TakenIn::Not(why);
    assert_eq!(
        take_in(&repo.root, "main").unwrap(),
        not(InTheWay::Loose(1))
    );
    repo.commit_all("own again");
    assert_eq!(
        take_in(&repo.root, "main").unwrap(),
        not(InTheWay::OwnCommits(1))
    );
    git(&repo.root, &["switch", "--quiet", "-c", "drinks"]);
    let other = InTheWay::AnotherBranch("drinks".to_owned());
    assert_eq!(take_in(&repo.root, "main").unwrap(), not(other));
    assert_eq!(lags_behind(&repo.root, "main").unwrap(), 0);
    assert_eq!(menu(&repo), None);
}

#[test]
fn a_file_that_only_the_person_has_is_never_replaced() {
    for (own, comes) in [
        (".env", ".env"),
        ("cache/notes.txt", "cache"),
        ("cache", "cache/notes.txt"),
    ] {
        let repo = Repo::with_origin();
        repo.write(".gitignore", ".env\ncache\n");
        repo.commit_all("what is not for git");
        repo.git(&["push", "--quiet", "origin", "main"]);
        pushed_there(&repo, comes, "TEMPLATE\n");
        repo.write(own, "MY_SECRET=1\n");
        let taken = take_in(&repo.root, "main");
        let kept = fs::read_to_string(repo.path(own)).unwrap_or_default();
        assert_eq!(kept, "MY_SECRET=1\n", "{own} is as it was");
        let stands = InTheWay::OwnFiles(vec![own.to_owned()]);
        assert_eq!(taken.unwrap(), TakenIn::Not(stands));
        assert_eq!(lags_behind(&repo.root, "main").unwrap(), 1);
    }
}

#[test]
fn an_edit_that_git_was_told_not_to_see_stays_and_is_named() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let repo = Repo::with_origin();
        merged_there(&repo, "latte 1350");
        assert_eq!(take_in(&repo.root, "main").unwrap(), TakenIn::Commits(1));
        merged_there(&repo, "tea 750");
        repo.git(&["update-index", flag, "menu.txt"]);
        repo.write("menu.txt", "mine");
        let taken = take_in(&repo.root, "main");
        assert_eq!(menu(&repo).as_deref(), Some("mine"), "{flag}");
        let stands = InTheWay::OwnEdits(vec!["menu.txt".to_owned()]);
        assert_eq!(taken.unwrap(), TakenIn::Not(stands), "{flag}");
    }
}

#[test]
fn a_new_file_of_the_person_stays_and_is_named() {
    let repo = Repo::with_origin();
    merged_there(&repo, "latte 1350");
    repo.write("menu.txt", "mine");
    let taken = take_in(&repo.root, "main").unwrap();
    let stands = InTheWay::OwnEdits(vec!["menu.txt".to_owned()]);
    assert_eq!(taken, TakenIn::Not(stands));
    assert_eq!(menu(&repo).as_deref(), Some("mine"));
}
