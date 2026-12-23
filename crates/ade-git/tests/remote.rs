#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_git::{
    GitError, compare_url, has_origin, home_page, push, restore_origin, set_origin, snapshot,
};
use support::Repo;

fn with_origin_url(url: &str) -> Repo {
    let repo = Repo::new();
    repo.git(&["remote", "add", "origin", url]);
    repo.git(&["switch", "--quiet", "-c", "feature/review-panel"]);
    repo
}

#[test]
fn github_remotes_get_a_compare_link_in_every_url_form() {
    let expected = Some(
        "https://github.com/usta-dev/usta/compare/main...feature/review-panel?expand=1".to_owned(),
    );

    for url in [
        "https://github.com/usta-dev/usta.git",
        "https://github.com/usta-dev/usta",
        "https://token@github.com/usta-dev/usta.git/",
        "git@github.com:usta-dev/usta.git",
        "ssh://git@github.com/usta-dev/usta.git",
        "ssh://git@github.com:22/usta-dev/usta",
    ] {
        let repo = with_origin_url(url);
        assert_eq!(compare_url(&repo.root, "main").unwrap(), expected, "{url}");
    }
}

#[test]
fn branch_names_are_escaped_in_the_compare_link() {
    let repo = Repo::new();
    repo.git(&[
        "remote",
        "add",
        "origin",
        "git@github.com:usta-dev/usta.git",
    ]);
    repo.git(&["switch", "--quiet", "-c", "fix/#42-наме"]);

    assert_eq!(
        compare_url(&repo.root, "release 1").unwrap().as_deref(),
        Some(
            "https://github.com/usta-dev/usta/compare/release%201...fix/%2342-%D0%BD%D0%B0%D0%BC%D0%B5?expand=1"
        )
    );
}

#[test]
fn other_hosts_missing_remotes_and_detached_heads_have_no_compare_link() {
    for url in [
        "https://gitlab.com/usta-dev/usta.git",
        "git@bitbucket.org:usta-dev/usta.git",
        "https://github.com.evil.example/usta-dev/usta.git",
        "/srv/git/usta.git",
        "https://github.com/only-an-owner",
    ] {
        let repo = with_origin_url(url);
        assert_eq!(compare_url(&repo.root, "main").unwrap(), None, "{url}");
    }
    let bare = Repo::new();
    assert_eq!(compare_url(&bare.root, "main").unwrap(), None);
    let detached = with_origin_url("https://github.com/usta-dev/usta.git");
    detached.git(&["checkout", "--quiet", "--detach"]);
    assert_eq!(compare_url(&detached.root, "main").unwrap(), None);
}

#[test]
fn pushing_publishes_the_current_branch_and_tracks_it() {
    let repo = Repo::with_origin();
    repo.git(&["switch", "--quiet", "-c", "feature/push"]);
    repo.write("pushed.txt", "pushed\n");
    let id = repo.commit_all("pushed");

    push(&repo.root).unwrap();

    let origin = repo.base.join("origin.git");
    assert_eq!(
        support::git(
            &origin,
            &["rev-parse", "--short=7", "refs/heads/feature/push"]
        ),
        id
    );
    let seen = snapshot(&repo.root).unwrap();
    assert_eq!(seen.upstream.as_deref(), Some("origin/feature/push"));
    assert_eq!((seen.ahead, seen.behind), (0, 0));

    repo.write("pushed.txt", "pushed again\n");
    repo.commit_all("again");
    assert_eq!(snapshot(&repo.root).unwrap().ahead, 1);
    push(&repo.root).unwrap();
    assert_eq!(snapshot(&repo.root).unwrap().ahead, 0);
}

#[test]
fn pushing_needs_a_remote_and_a_branch() {
    let lonely = Repo::new();
    assert!(matches!(push(&lonely.root), Err(GitError::NoRemote)));

    let detached = Repo::with_origin();
    detached.git(&["checkout", "--quiet", "--detach"]);
    assert!(matches!(push(&detached.root), Err(GitError::Detached)));

    let unreachable = Repo::new();
    let missing = unreachable.base.join("missing.git");
    unreachable.git(&["remote", "add", "origin", missing.to_str().unwrap()]);
    assert!(matches!(
        push(&unreachable.root),
        Err(GitError::Command { stderr, .. }) if !stderr.is_empty()
    ));
}

#[test]
fn a_repository_without_a_remote_gets_one_and_its_page() {
    let repo = Repo::new();
    for address in ["", "  ", "--upload-pack=touch", "two words"] {
        assert!(set_origin(&repo.root, address).is_err(), "{address}");
    }
    assert!(!has_origin(&repo.root).unwrap());
    set_origin(&repo.root, " git@github.com:usta-dev/shop.git\n").unwrap();
    assert!(has_origin(&repo.root).unwrap());
    assert_eq!(
        home_page(&repo.root).as_deref(),
        Some("https://github.com/usta-dev/shop")
    );
}

#[test]
fn an_address_can_be_corrected_and_the_one_before_comes_back() {
    let repo = with_origin_url("https://github.com/usta-dev/usta.git");
    let before = set_origin(&repo.root, "https://github.com/usta-dev/shop.git").unwrap();
    assert_eq!(
        before.as_deref(),
        Some("https://github.com/usta-dev/usta.git")
    );
    assert_eq!(
        repo.git(&["remote", "get-url", "origin"]),
        "https://github.com/usta-dev/shop.git"
    );
    restore_origin(&repo.root, before.as_deref()).unwrap();
    assert_eq!(
        repo.git(&["remote", "get-url", "origin"]),
        "https://github.com/usta-dev/usta.git"
    );

    let lonely = Repo::new();
    let before = set_origin(&lonely.root, "https://github.com/usta-dev/shop.git").unwrap();
    assert_eq!(before, None);
    restore_origin(&lonely.root, before.as_deref()).unwrap();
    assert!(!has_origin(&lonely.root).unwrap());
}
