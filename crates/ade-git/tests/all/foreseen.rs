#![cfg(unix)]

use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt as _;

use ade_core::{Foreseen, Mine, Moment, Stays};
use ade_git::{Checkpoints, GitError};
use chrono::{TimeDelta, Utc};

use crate::support::{Repo, git};

const SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

fn kept(repo: &Repo) -> Checkpoints {
    Checkpoints::of(&repo.root, SESSION).unwrap()
}

fn shop() -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "build/\n.env\n");
    for (file, text) in [
        ("cart.rs", "one\n"),
        ("old.rs", "old\n"),
        ("run.sh", "go\n"),
    ] {
        repo.write(file, text);
    }
    fs::set_permissions(repo.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    repo.commit_all("shop");
    repo
}

fn mine(path: &str, agent_too: bool) -> Mine {
    Mine {
        path: path.to_owned(),
        agent_too,
    }
}

fn agents_turn(repo: &Repo) -> String {
    let point = kept(repo).take("Add coupons").unwrap();
    repo.write("cart.rs", "one\nand a coupon\n");
    repo.write("coupon.rs", "a coupon\n");
    fs::remove_file(repo.path("run.sh")).unwrap();
    kept(repo).mark(Moment::After).unwrap();
    point.id
}

fn on_disk(repo: &Repo) -> Vec<String> {
    let status = git(&repo.root, &["status", "--porcelain"]);
    let cart = repo.read("cart.rs");
    vec![status, cart]
}

#[test]
fn a_look_ahead_tells_what_would_change_and_changes_nothing() {
    let repo = shop();
    let id = agents_turn(&repo);
    let before = on_disk(&repo);
    let foreseen = kept(&repo).foresee(&id).unwrap();
    assert_eq!(on_disk(&repo), before);
    assert_eq!(foreseen.change, ["cart.rs"]);
    assert_eq!(foreseen.go, ["coupon.rs"]);
    assert_eq!(foreseen.come_again, ["run.sh"]);
    assert_eq!((foreseen.mine.len(), foreseen.knows_mine), (0, true));
    assert!(!foreseen.is_nothing() && !foreseen.is_only_mine());
    let count = |path: &str| {
        let found = foreseen.counts.iter().find(|count| count.path == path);
        found.map(|count| (count.added, count.removed))
    };
    assert_eq!(count("cart.rs"), Some((1, 0)));
    assert_eq!(count("run.sh"), Some((0, 1)));

    let seen = Some(foreseen.seen.as_str());
    let went = kept(&repo).go_back_as_seen(&id, seen, &[]).unwrap();
    assert_eq!(went.failed, Vec::<String>::new());
    assert_eq!(repo.read("cart.rs"), "one\n");
    assert!(!repo.path("coupon.rs").exists());
    let mode = fs::metadata(repo.path("run.sh")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o755);
    assert_eq!(git(&repo.root, &["status", "--porcelain"]), "");
    let again = kept(&repo).foresee(&id).unwrap();
    assert!(again.is_nothing(), "{again:?}");
}

#[test]
fn what_a_person_changed_after_the_turn_is_his_and_can_be_left_alone() {
    let repo = shop();
    let id = agents_turn(&repo);
    repo.write("cart.rs", "one\nand a coupon\nand my line\n");
    repo.write("old.rs", "old, and mine\n");
    repo.write("notes.md", "my notes\n");
    let foreseen = kept(&repo).foresee(&id).unwrap();
    let all = [
        mine("cart.rs", true),
        mine("notes.md", false),
        mine("old.rs", false),
    ];
    assert_eq!(foreseen.mine, all);
    assert!(!foreseen.is_only_mine(), "the agent made files too");

    let leave: Vec<String> = all.iter().map(|mine| mine.path.clone()).collect();
    let seen = Some(foreseen.seen.as_str());
    let went = kept(&repo).go_back_as_seen(&id, seen, &leave).unwrap();
    let mut left = went.left_mine.clone();
    left.sort();
    assert_eq!(left, leave);
    assert_eq!(repo.read("cart.rs"), "one\nand a coupon\nand my line\n");
    assert_eq!(repo.read("old.rs"), "old, and mine\n");
    assert_eq!(repo.read("notes.md"), "my notes\n");
    assert!(!repo.path("coupon.rs").exists(), "the agent made it");
    assert!(repo.path("run.sh").exists(), "the agent deleted it");
    let rest = kept(&repo).foresee(&id).unwrap();
    assert!(rest.is_only_mine(), "{rest:?}");

    let went = kept(&repo).go_back(&id).unwrap();
    assert_eq!(repo.read("cart.rs"), "one\n");
    assert!(!repo.path("notes.md").exists());
    kept(&repo).go_back(&went.saved.id).unwrap();
    assert_eq!(repo.read("cart.rs"), "one\nand a coupon\nand my line\n");
    assert_eq!(repo.read("notes.md"), "my notes\n");
}

#[test]
fn files_that_changed_while_somebody_looked_stop_the_return() {
    let repo = shop();
    let id = agents_turn(&repo);
    let foreseen = kept(&repo).foresee(&id).unwrap();
    repo.write("old.rs", "written meanwhile\n");
    let before = on_disk(&repo);
    let seen = Some(foreseen.seen.as_str());
    let refused = kept(&repo).go_back_as_seen(&id, seen, &[]);
    let Err(GitError::ChangedMeanwhile(paths)) = refused else {
        panic!("it went back: {refused:?}");
    };
    assert_eq!(paths, ["old.rs"]);
    assert_eq!(on_disk(&repo), before);
    assert_eq!(
        kept(&repo).list().unwrap().len(),
        1,
        "no point is left over"
    );
    let Foreseen { mine: his, .. } = kept(&repo).foresee(&id).unwrap();
    assert_eq!(his, [mine("old.rs", false)]);
}

#[test]
fn files_that_are_not_kept_are_named_with_the_reason() {
    let repo = shop();
    repo.write(".env", "KEY=1\n");
    let huge = |bytes: u64| {
        let film = File::create(repo.path("film.mov")).unwrap();
        film.set_len(bytes).unwrap();
    };
    huge(40 * 1024 * 1024);
    let inner = repo.path("vendor/kit");
    fs::create_dir_all(&inner).unwrap();
    git(&inner, &["init", "--quiet"]);
    fs::write(inner.join("kit.rs"), "kit\n").unwrap();
    let id = agents_turn(&repo);
    repo.write(".env", "KEY=2\n");
    huge(41 * 1024 * 1024);
    fs::write(inner.join("kit.rs"), "kit, changed\n").unwrap();

    let foreseen = kept(&repo).foresee(&id).unwrap();
    let stays = |path: &str| {
        let found = foreseen.stay.iter().find(|(name, _)| name == path);
        found.map(|(_, why)| *why)
    };
    assert_eq!(stays(".env"), Some(Stays::Ignored), "{foreseen:?}");
    assert_eq!(stays("film.mov"), Some(Stays::TooLarge));
    assert_eq!(stays("vendor/kit/"), Some(Stays::OwnRepository));
    kept(&repo).go_back(&id).unwrap();
    assert_eq!(repo.read(".env"), "KEY=2\n");
    assert_eq!(repo.read("vendor/kit/kit.rs"), "kit, changed\n");
    let film = fs::metadata(repo.path("film.mov")).unwrap();
    assert_eq!(film.len(), 41 * 1024 * 1024);
}

#[test]
fn an_agent_that_goes_on_by_itself_is_not_taken_for_the_person() {
    let repo = shop();
    let id = agents_turn(&repo);
    repo.write("old.rs", "mine\n");
    kept(&repo).mark(Moment::Again).unwrap();
    repo.write("later.rs", "made after a report came\n");
    kept(&repo).mark(Moment::After).unwrap();
    let foreseen = kept(&repo).foresee(&id).unwrap();
    assert_eq!(foreseen.mine, [mine("old.rs", false)]);
    assert!(foreseen.knows_mine);
    assert_eq!(kept(&repo).list().unwrap().len(), 1, "marks are not shown");
}

#[test]
fn without_the_end_of_a_turn_nobody_can_say_whose_the_files_are() {
    let repo = shop();
    let first = kept(&repo).take("Add coupons").unwrap();
    repo.write("cart.rs", "changed by somebody\n");
    assert!(!kept(&repo).foresee(&first.id).unwrap().knows_mine);
    kept(&repo).take("Go on").unwrap();
    let foreseen = kept(&repo).foresee(&first.id).unwrap();
    assert_eq!((foreseen.mine.len(), foreseen.knows_mine), (0, false));
}

#[test]
fn what_a_person_saved_during_a_turn_is_theirs() {
    let repo = shop();
    kept(&repo).take("Earlier").unwrap();
    let saved = |path: &str| {
        Checkpoints::are_saved_by_hand(&repo.root, &[repo.path(path)]).unwrap();
    };
    saved("cart.rs");
    std::thread::sleep(std::time::Duration::from_millis(5));
    let point = kept(&repo).take("Add coupons").unwrap();
    repo.write("cart.rs", "one\nand a coupon\n");
    repo.write("old.rs", "my own line\n");
    saved("old.rs");
    kept(&repo).mark(Moment::After).unwrap();
    let foreseen = kept(&repo).foresee(&point.id).unwrap();
    assert_eq!(foreseen.mine, [mine("old.rs", true)], "nobody else knows");

    let left = ["old.rs".to_owned()];
    let went = kept(&repo).go_back_as_seen(&point.id, None, &left).unwrap();
    assert_eq!(went.left_mine, left);
    assert_eq!(repo.read("old.rs"), "my own line\n");
    assert_eq!(repo.read("cart.rs"), "one\n");
}

#[test]
fn a_folder_without_points_keeps_no_notes() {
    let repo = shop();
    Checkpoints::are_saved_by_hand(&repo.root, &[repo.path("old.rs")]).unwrap();
    assert!(!repo.root.join(".git/usta").exists());
}

#[test]
fn the_last_save_by_hand_is_known_for_each_folder_of_a_repository() {
    let repo = shop();
    repo.write("api/total.rs", "one\n");
    kept(&repo).take("Add coupons").unwrap();
    let before = Utc::now() - TimeDelta::seconds(1);
    let last = |folder: &str, since| {
        let folder = repo.path(folder);
        kept(&repo).last_saved_by_hand(&folder, since).unwrap()
    };
    assert_eq!(last("", before), None);
    Checkpoints::are_saved_by_hand(&repo.root, &[repo.path("cart.rs")]).unwrap();
    let saved = last("", before).unwrap();
    assert!(saved > before);
    assert_eq!(last("", saved), None, "nothing after it");
    assert_eq!(last("api", before), None, "another folder");
}
