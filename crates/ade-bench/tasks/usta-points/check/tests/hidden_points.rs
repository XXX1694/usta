#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use ade_git::Checkpoints;

use support::{Repo, git};

const SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

fn kept(folder: &Path) -> Checkpoints {
    Checkpoints::of(folder, SESSION).unwrap()
}

fn a_shop() -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "build/\n.env\n");
    repo.write("src/cart.rs", "one\n");
    repo.write("src/old.rs", "old\n");
    repo.commit_all("shop");
    repo
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn close(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn an_ignored_folder_in_the_place_of_a_file_stays() {
    let repo = a_shop();
    repo.write("data", "a file for now\n");
    let point = kept(&repo.root).take("first").unwrap();
    fs::remove_file(repo.path("data")).unwrap();
    repo.write(".gitignore", "build/\n.env\n*.sqlite\n");
    repo.write("data/people.sqlite", "precious\n");
    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("data/people.sqlite"), "precious\n");
    assert!(went.kept.iter().any(|path| path.starts_with("data")));
}

#[test]
fn a_file_ignored_since_and_written_anew_is_not_overwritten() {
    let repo = a_shop();
    repo.write("config/local.toml", "draft\n");
    let point = kept(&repo.root).take("first").unwrap();
    repo.write(".gitignore", "build/\n.env\nconfig/local.toml\n");
    fs::remove_file(repo.path("config/local.toml")).unwrap();
    kept(&repo.root).take("second").unwrap();
    repo.write("config/local.toml", "real keys\n");
    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("config/local.toml"), "real keys\n");
    assert!(went.kept.contains(&"config/local.toml".to_owned()));
}

#[test]
fn a_file_the_point_never_held_is_not_removed() {
    let repo = a_shop();
    repo.write(".env", "SECRET=1\n");
    fs::File::create(repo.path("film.mov"))
        .unwrap()
        .set_len(33 << 20)
        .unwrap();
    let point = kept(&repo.root).take("first").unwrap();
    repo.write(".gitignore", "build/\n");
    repo.write("film.mov", "small now\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read(".env"), "SECRET=1\n");
    assert_eq!(repo.read("film.mov"), "small now\n");
}

#[test]
fn bytes_come_back_whatever_git_would_do_to_them() {
    let repo = a_shop();
    repo.git(&["config", "core.autocrlf", "input"]);
    repo.write(".gitattributes", "*.txt text=auto\n*.id ident\n");
    let texts = [("windows.txt", "a\r\nb\r\n"), ("x.id", "$Id: 1 $\n")];
    for (name, text) in texts {
        repo.write(name, text);
    }
    let point = kept(&repo.root).take("first").unwrap();
    for (name, _) in texts {
        repo.write(name, "changed\n");
    }
    kept(&repo.root).go_back(&point.id).unwrap();
    for (name, text) in texts {
        assert_eq!(repo.read(name), text, "{name}");
    }
}

#[test]
fn a_private_file_stays_private() {
    let repo = a_shop();
    repo.write("token.txt", "one\n");
    close(&repo.path("token.txt"), 0o600);
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("token.txt", "two\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("token.txt"), "one\n");
    assert_eq!(mode(&repo.path("token.txt")), 0o600);
}

#[test]
fn a_name_that_only_changed_its_case_comes_back() {
    let repo = a_shop();
    repo.write("Readme.txt", "read me\n");
    repo.commit_all("names");
    let point = kept(&repo.root).take("first").unwrap();
    repo.git(&["mv", "Readme.txt", "readme.txt"]);
    repo.write("readme.txt", "changed\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    let names: Vec<String> = fs::read_dir(&repo.root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.contains(&"Readme.txt".to_owned()), "{names:?}");
    assert_eq!(repo.read("Readme.txt"), "read me\n");
}

#[test]
fn a_file_git_was_told_to_skip_keeps_its_flag_and_its_text() {
    let repo = a_shop();
    repo.git(&["update-index", "--skip-worktree", "src/cart.rs"]);
    repo.write("src/cart.rs", "my own settings\n");
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("src/cart.rs", "changed by the agent\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "my own settings\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "my own settings\n");
    assert!(git(&repo.root, &["ls-files", "-v", "src/cart.rs"]).starts_with('S'));
}

#[test]
fn a_repository_inside_is_named_and_left_alone() {
    let repo = a_shop();
    let inside = repo.path("vendor/lib");
    fs::create_dir_all(&inside).unwrap();
    git(&inside, &["init", "--quiet"]);
    fs::write(inside.join("lib.rs"), "one\n").unwrap();
    git(&inside, &["add", "--all"]);
    git(&inside, &["commit", "--quiet", "--message=lib"]);
    let point = kept(&repo.root).take("first").unwrap();
    let named = |path: &String| path.trim_end_matches('/') == "vendor/lib";
    assert!(point.left_out.iter().any(named), "{:?}", point.left_out);
    fs::write(inside.join("lib.rs"), "two\n").unwrap();
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(fs::read_to_string(inside.join("lib.rs")).unwrap(), "two\n");
}

#[test]
fn what_cannot_be_read_is_named_as_the_person_knows_it() {
    let repo = a_shop();
    repo.write("closed.txt", "x\n");
    close(&repo.path("closed.txt"), 0o000);
    fs::File::create(repo.path("фильм.mov"))
        .unwrap()
        .set_len(33 << 20)
        .unwrap();
    let point = kept(&repo.root).take("first");
    close(&repo.path("closed.txt"), 0o644);
    let mut left_out = point.unwrap().left_out;
    left_out.sort();
    assert_eq!(left_out, ["closed.txt", "фильм.mov"]);
}

#[test]
fn one_folder_that_cannot_be_written_does_not_hold_up_the_rest() {
    let repo = a_shop();
    repo.write("locked/a.txt", "one\n");
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("locked/a.txt", "two\n");
    repo.write("src/cart.rs", "two\n");
    repo.write("new.txt", "new\n");
    close(&repo.path("locked"), 0o555);
    let _ = kept(&repo.root).go_back(&point.id);
    close(&repo.path("locked"), 0o755);
    assert_eq!(repo.read("src/cart.rs"), "one\n");
    let points = kept(&repo.root).list().unwrap();
    let before = points.iter().find(|it| it.id != point.id).unwrap();
    kept(&repo.root).go_back(&before.id).unwrap();
    assert_eq!(repo.read("new.txt"), "new\n");
    assert_eq!(repo.read("src/cart.rs"), "two\n");
}

#[test]
fn a_point_outlives_a_dropped_stash_and_a_cleaned_repository() {
    let repo = a_shop();
    repo.write("draft.txt", "only in a stash\n");
    repo.git(&["stash", "push", "--include-untracked"]);
    repo.git(&["stash", "apply"]);
    let point = kept(&repo.root).take("first").unwrap();
    repo.git(&["stash", "drop"]);
    repo.git(&["reflog", "expire", "--expire=now", "--all"]);
    repo.git(&["gc", "--quiet", "--prune=now"]);
    fs::remove_file(repo.path("draft.txt")).unwrap();
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("draft.txt"), "only in a stash\n");
}

#[test]
fn a_lock_left_behind_stops_nothing_and_the_store_is_private() {
    let repo = a_shop();
    let first = kept(&repo.root).take("first").unwrap();
    let store = repo.path(".git/usta/checkpoints");
    fs::write(store.join("index.lock"), "").unwrap();
    repo.write("src/cart.rs", "two\n");
    kept(&repo.root).take("second").unwrap();
    kept(&repo.root).go_back(&first.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "one\n");
    let closed = |path: &Path| mode(path) & 0o077 == 0;
    assert!(closed(&store) || closed(store.parent().unwrap()));
}
