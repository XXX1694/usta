use std::fs;
use std::path::PathBuf;

use crate::support::{Repo, git};
use ade_git::{InTheWay, TakenIn, lags_behind, take_in};

fn merged_there(repo: &Repo, text: &str) {
    let other: PathBuf = repo.base.join("the-server-merges");
    let origin = repo.base.join("origin.git");
    if !other.exists() {
        let (origin, other) = (origin.to_str().unwrap(), other.to_str().unwrap());
        git(&repo.base, &["clone", "--quiet", origin, other]);
    }
    fs::write(other.join("menu.txt"), text).unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", text]);
    git(&other, &["push", "--quiet", "origin", "main"]);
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
