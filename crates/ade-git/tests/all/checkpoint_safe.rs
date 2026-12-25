#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use ade_git::Checkpoints;

use crate::support::{self, Repo, git};

const SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

fn kept(folder: &Path) -> Checkpoints {
    Checkpoints::of(folder, SESSION).unwrap()
}

fn a_shop() -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "build/\n.env\n");
    repo.write("src/cart.rs", "one\n");
    repo.write("src/old.rs", "old\n");
    repo.write("notes with space é.md", "note\n");
    repo.commit_all("shop");
    repo
}

#[test]
fn what_no_point_holds_is_never_written_over_or_removed() {
    let repo = a_shop();
    repo.write("data", "a file for now\n");
    repo.write("config/local.toml", "draft\n");
    let point = kept(&repo.root).take("first").unwrap();
    fs::remove_file(repo.path("data")).unwrap();
    repo.write(".gitignore", "build/\n.env\n*.sqlite\nconfig/local.toml\n");
    repo.write("data/people.sqlite", "precious\n");
    fs::remove_file(repo.path("config/local.toml")).unwrap();
    kept(&repo.root).take("second").unwrap();
    repo.write("config/local.toml", "real keys\n");
    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("data/people.sqlite"), "precious\n");
    assert_eq!(repo.read("config/local.toml"), "real keys\n");
    let mut kept = went.kept;
    kept.sort();
    assert_eq!(kept, ["config/local.toml", "data"]);
    assert_eq!(repo.read(".gitignore"), "build/\n.env\n");
}

#[test]
fn a_file_the_point_did_not_know_stays_when_it_is_no_longer_ignored() {
    let repo = a_shop();
    repo.write(".env", "SECRET=1\n");
    fs::File::create(repo.path("film.mov"))
        .unwrap()
        .set_len(33 << 20)
        .unwrap();
    let point = kept(&repo.root).take("first").unwrap();
    repo.write(".gitignore", "build/\n");
    repo.write("film.mov", "small now\n");
    repo.write("made.txt", "by the agent\n");
    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read(".env"), "SECRET=1\n");
    assert_eq!(repo.read("film.mov"), "small now\n");
    assert_eq!(went.removed, ["made.txt"]);
    assert_eq!(repo.read(".gitignore"), "build/\n.env\n");
}

#[test]
fn bytes_come_back_as_they_were_whatever_git_would_do_to_them() {
    let repo = a_shop();
    repo.git(&["config", "core.autocrlf", "input"]);
    repo.git(&["config", "filter.lock.clean", "false"]);
    repo.git(&["config", "filter.lock.required", "true"]);
    repo.write(
        ".gitattributes",
        "*.txt text=auto\n*.key filter=lock\n*.id ident\n",
    );
    let texts = [
        ("windows.txt", "a\r\nb\r\n"),
        ("own.key", "k\r\n"),
        ("x.id", "$Id: 1 $\n"),
    ];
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
fn one_folder_that_cannot_be_written_is_told_and_the_rest_comes_back() {
    let repo = a_shop();
    repo.write("locked/a.txt", "one\n");
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("locked/a.txt", "two\n");
    repo.write("src/cart.rs", "two\n");
    repo.write("new.txt", "new\n");
    let lock = |mode| fs::set_permissions(repo.path("locked"), fs::Permissions::from_mode(mode));
    lock(0o555).unwrap();
    let went = kept(&repo.root).go_back(&point.id);
    lock(0o755).unwrap();
    let went = went.unwrap();
    assert_eq!(went.failed.len(), 1);
    assert!(
        went.failed[0].starts_with("locked/a.txt: "),
        "{:?}",
        went.failed
    );
    assert_eq!(repo.read("src/cart.rs"), "one\n");
    assert!(!repo.path("new.txt").exists());
    kept(&repo.root).go_back(&went.saved.id).unwrap();
    assert_eq!(repo.read("new.txt"), "new\n");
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
fn an_unreadable_file_or_a_lock_left_behind_stops_no_point() {
    let repo = a_shop();
    repo.write("closed.txt", "x\n");
    fs::set_permissions(repo.path("closed.txt"), fs::Permissions::from_mode(0o000)).unwrap();
    let first = kept(&repo.root).take("first").unwrap();
    assert_eq!(first.left_out, ["closed.txt"]);
    fs::write(repo.path(".git/usta/checkpoints/index.lock"), "").unwrap();
    repo.write("src/cart.rs", "two\n");
    kept(&repo.root).take("second").unwrap();
    kept(&repo.root).go_back(&first.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "one\n");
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
    assert_eq!(point.left_out, ["vendor/lib/"]);
    fs::write(inside.join("lib.rs"), "two\n").unwrap();
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(fs::read_to_string(inside.join("lib.rs")).unwrap(), "two\n");
}

#[test]
fn a_file_ignored_since_is_no_longer_stored_and_nobody_else_may_look() {
    let repo = a_shop();
    repo.write("keys.txt", "FIRST-SECRET\n");
    kept(&repo.root).take("first").unwrap();
    repo.write(".gitignore", "build/\n.env\nkeys.txt\n");
    repo.write("keys.txt", "SECOND-SECRET\n");
    let point = kept(&repo.root).take("second").unwrap();
    let own = repo.path(".git/usta/checkpoints");
    assert!(!support::files_of_point(&repo, SESSION, &point.id).contains("keys.txt"));
    let mode = fs::metadata(&own).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);
    kept(&repo.root).forget().unwrap();
    assert!(!own.exists());
}

#[test]
fn a_private_file_stays_private_and_a_name_in_any_script_is_told_as_it_is() {
    let repo = a_shop();
    repo.write("token.txt", "one\n");
    fs::set_permissions(repo.path("token.txt"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::File::create(repo.path("фильм.mov"))
        .unwrap()
        .set_len(33 << 20)
        .unwrap();
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("token.txt", "two\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    let mode = fs::metadata(repo.path("token.txt"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(kept(&repo.root).list().unwrap()[0].left_out, ["фильм.mov"]);
}

#[test]
fn a_file_the_person_told_git_to_skip_is_kept_as_it_is_on_disk() {
    let repo = a_shop();
    repo.git(&["update-index", "--skip-worktree", "src/cart.rs"]);
    repo.write("src/cart.rs", "my own settings\n");
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("src/cart.rs", "changed by the agent\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "my own settings\n");
    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert!(went.written.is_empty());
    assert_eq!(repo.read("src/cart.rs"), "my own settings\n");
}

#[test]
fn a_point_taken_while_the_agent_already_worked_says_so() {
    let repo = a_shop();
    let begun = std::sync::atomic::AtomicBool::new(true);
    let late = kept(&repo.root).take_while("first", &begun).unwrap();
    assert!(late.late);
    assert!(kept(&repo.root).list().unwrap()[0].late);
    assert!(!kept(&repo.root).take("second").unwrap().late);
}

#[test]
fn a_name_that_only_changed_its_case_comes_back_and_nothing_is_lost() {
    let repo = a_shop();
    repo.write("Readme.txt", "read me\n");
    repo.write("Lib/part.rs", "part\n");
    repo.commit_all("names");
    let point = kept(&repo.root).take("first").unwrap();
    repo.git(&["mv", "Readme.txt", "readme.txt"]);
    fs::rename(repo.path("Lib"), repo.path("aside")).unwrap();
    fs::rename(repo.path("aside"), repo.path("lib")).unwrap();
    repo.git(&["add", "--all"]);
    repo.write("readme.txt", "changed\n");
    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert!(went.failed.is_empty(), "{:?}", went.failed);
    let mut names: Vec<String> = fs::read_dir(&repo.root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.contains(&"Readme.txt".to_owned()), "{names:?}");
    assert_eq!(repo.read("Readme.txt"), "read me\n");
    assert_eq!(repo.read("Lib/part.rs"), "part\n");
}

#[test]
fn what_is_committed_is_not_stored_a_second_time() {
    let repo = a_shop();
    let mut noise = String::new();
    let mut seed = 1_u64;
    for _ in 0..200_000 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        noise.push_str(&format!("{seed:x}\n"));
    }
    repo.write("data.txt", &noise);
    repo.commit_all("data");
    repo.write("src/cart.rs", "two\n");
    kept(&repo.root).take("first").unwrap();
    let mut sizes = Vec::new();
    weigh(&repo.path(".git/usta/checkpoints/objects"), &mut sizes);
    let stored: u64 = sizes.iter().sum();
    assert!(stored < 100_000, "{stored}");
}

fn weigh(folder: &Path, sizes: &mut Vec<u64>) {
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            weigh(&entry.path(), sizes);
        } else {
            sizes.push(entry.metadata().unwrap().len());
        }
    }
}

#[test]
fn a_store_that_was_only_half_made_is_finished_first() {
    let repo = a_shop();
    let own = repo.path(".git/usta/checkpoints");
    fs::create_dir_all(&own).unwrap();
    git(&own, &["init", "--quiet", "--bare", "."]);
    repo.git(&["config", "core.autocrlf", "input"]);
    repo.write("windows.txt", "a\r\n");
    let point = kept(&repo.root).take("first").unwrap();
    fs::remove_file(repo.path("windows.txt")).unwrap();
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("windows.txt"), "a\r\n");
}

#[test]
fn a_private_file_that_was_deleted_comes_back_private() {
    let repo = a_shop();
    repo.write("token.txt", "one\n");
    fs::set_permissions(repo.path("token.txt"), fs::Permissions::from_mode(0o600)).unwrap();
    let point = kept(&repo.root).take("first").unwrap();
    fs::remove_file(repo.path("token.txt")).unwrap();
    kept(&repo.root).go_back(&point.id).unwrap();
    let mode = fs::metadata(repo.path("token.txt"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

fn holds_the_mark(folder: &Path) -> bool {
    let all = [
        "cat-file",
        "--batch-all-objects",
        "--batch-check=%(objectname)",
    ];
    let held = git(folder, &all);
    let mut held = held.lines();
    held.any(|object| git(folder, &["cat-file", "-p", object]).contains("USTA_LEAK"))
}

#[test]
fn a_point_stays_out_of_the_project() {
    let repo = Repo::new();
    repo.write("cart.rs", "one\n");
    repo.commit_all("shop");
    repo.write(".env", "KEY=USTA_LEAK_7f3a9c\n");
    let point = kept(&repo.root).take("first").unwrap();
    fs::remove_file(repo.path(".env")).unwrap();
    assert!(!holds_the_mark(&repo.root), "the project has it");

    let other = repo.base.join("other.git");
    let place = other.to_string_lossy().into_owned();
    repo.git(&["init", "--quiet", "--bare", &place]);
    repo.git(&["push", "--quiet", "--mirror", &place]);
    assert!(!holds_the_mark(&other), "a server got it");

    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read(".env"), "KEY=USTA_LEAK_7f3a9c\n");
}
