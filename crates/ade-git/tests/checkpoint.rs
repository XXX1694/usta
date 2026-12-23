#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use ade_git::{Checkpoints, GitError};

use support::{Repo, git};

const SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

fn kept(folder: &Path) -> Checkpoints {
    Checkpoints::of(folder, SESSION).unwrap()
}

fn what_the_person_sees(repo: &Repo) -> Vec<String> {
    [
        vec!["status", "--porcelain=v2", "--branch"],
        vec!["ls-files", "--stage"],
        vec!["diff", "--cached"],
        vec!["for-each-ref"],
        vec!["stash", "list"],
        vec!["log", "--all", "--format=%H"],
        vec!["reflog"],
        vec!["count-objects"],
    ]
    .iter()
    .map(|arguments| git(&repo.root, arguments))
    .collect()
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
fn what_a_subagent_or_a_command_changed_comes_back_and_the_persons_git_stays_as_it_was() {
    let repo = a_shop();
    repo.write("stashed.txt", "later\n");
    repo.git(&["stash", "push", "--include-untracked", "--message=mine"]);
    repo.write("src/cart.rs", "one\nstaged\n");
    repo.git(&["add", "src/cart.rs"]);
    repo.write("src/cart.rs", "one\nstaged\nnot staged\n");
    repo.write("draft.txt", "new and never added\n");
    let before = what_the_person_sees(&repo);

    let point = kept(&repo.root).take("Add coupons\nand more").unwrap();
    assert_eq!(point.note, "Add coupons");
    assert_eq!(what_the_person_sees(&repo), before);

    repo.write("src/cart.rs", "rewritten by a subagent\n");
    repo.write("src/deep/new/file.rs", "made by a subagent\n");
    repo.write("notes with space é.md", "changed by sed\n");
    fs::remove_file(repo.path("src/old.rs")).unwrap();
    fs::remove_file(repo.path("draft.txt")).unwrap();

    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "one\nstaged\nnot staged\n");
    assert_eq!(repo.read("src/old.rs"), "old\n");
    assert_eq!(repo.read("draft.txt"), "new and never added\n");
    assert_eq!(repo.read("notes with space é.md"), "note\n");
    assert!(!repo.path("src/deep").exists());
    assert_eq!(went.removed, ["src/deep/new/file.rs"]);
    assert_eq!(went.written.len(), 4);
    assert!(went.kept.is_empty() && !went.commits_stay);
    assert_eq!(what_the_person_sees(&repo), before);
}

#[test]
fn going_back_can_itself_be_taken_back() {
    let repo = a_shop();
    let first = kept(&repo.root).take("first").unwrap();
    repo.write("src/cart.rs", "two\n");
    repo.write("src/new.rs", "new\n");
    let went = kept(&repo.root).go_back(&first.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "one\n");
    kept(&repo.root).go_back(&went.saved.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "two\n");
    assert_eq!(repo.read("src/new.rs"), "new\n");
    let notes: Vec<String> = kept(&repo.root)
        .list()
        .unwrap()
        .into_iter()
        .map(|kept| kept.note)
        .collect();
    assert_eq!(notes, ["first", "Before going back", "Before going back"]);
}

#[test]
fn ignored_files_are_neither_kept_nor_touched() {
    let repo = a_shop();
    repo.write(".env", "SECRET=1\n");
    repo.write("build/out.bin", "built\n");
    fs::write(repo.path(".git/info/exclude"), "private.txt\n").unwrap();
    repo.write("private.txt", "mine\n");
    let point = kept(&repo.root).take("first").unwrap();
    let own = repo.path(".git/usta/checkpoints");
    let name = format!("refs/usta/{SESSION}/{}", point.id);
    let own = own.to_string_lossy().into_owned();
    let files = git(
        &repo.root,
        &["--git-dir", &own, "ls-tree", "-r", "--name-only", &name],
    );
    for secret in [".env", "out.bin", "private.txt"] {
        assert!(!files.contains(secret), "{files}");
    }
    repo.write(".env", "SECRET=2\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read(".env"), "SECRET=2\n");
    assert_eq!(repo.read("private.txt"), "mine\n");
}

#[test]
fn the_changes_since_a_message_are_counted_whoever_made_them() {
    let repo = a_shop();
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("src/cart.rs", "one\ntwo\n");
    fs::remove_file(repo.path("src/old.rs")).unwrap();
    repo.commit_all("agent");
    repo.write("new file.txt", "a\nb\nc\n");
    let mut changes: Vec<_> = kept(&repo.root)
        .changes_since(&point.id)
        .unwrap()
        .into_iter()
        .map(|change| (change.path, change.added, change.removed))
        .collect();
    changes.sort();
    let wanted = [
        ("new file.txt", 3, 0),
        ("src/cart.rs", 1, 0),
        ("src/old.rs", 0, 1),
    ];
    assert_eq!(changes, wanted.map(|(path, a, r)| (path.to_owned(), a, r)));
    assert_eq!(kept(&repo.root).list().unwrap().len(), 1);
}

#[test]
fn a_huge_file_is_named_and_left_alone() {
    let repo = a_shop();
    let huge = repo.path("video.mov");
    fs::File::create(&huge).unwrap().set_len(33 << 20).unwrap();
    let point = kept(&repo.root).take("first").unwrap();
    assert_eq!(point.left_out, ["video.mov"]);
    fs::File::create(&huge).unwrap().set_len(34 << 20).unwrap();
    repo.write("src/cart.rs", "two\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "one\n");
    assert_eq!(fs::metadata(&huge).unwrap().len(), 34 << 20);

    let small = kept(&repo.root).take("small").unwrap();
    fs::File::create(repo.path("src/cart.rs"))
        .unwrap()
        .set_len(40 << 20)
        .unwrap();
    let went = kept(&repo.root).go_back(&small.id).unwrap();
    assert_eq!(went.kept, ["src/cart.rs"]);
    assert_eq!(
        fs::metadata(repo.path("src/cart.rs")).unwrap().len(),
        40 << 20
    );
}

#[test]
fn commits_made_since_stay_and_that_is_said() {
    let repo = a_shop();
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("src/cart.rs", "two\n");
    let head = repo.commit_all("agent");
    let went = kept(&repo.root).go_back(&point.id).unwrap();
    assert!(went.commits_stay);
    assert_eq!(repo.read("src/cart.rs"), "one\n");
    let now = repo.git(&["rev-parse", "HEAD"]);
    assert!(now.starts_with(head.trim()), "{now}");
}

#[test]
fn a_folder_without_git_says_so_and_a_repository_without_commits_works() {
    let folder = tempfile::tempdir().unwrap();
    let none = Checkpoints::of(folder.path(), SESSION);
    assert!(matches!(none, Err(GitError::NotARepository(_))));
    let repo = Repo::empty();
    repo.write("a.txt", "one\n");
    let point = kept(&repo.root).take("first").unwrap();
    repo.write("a.txt", "two\n");
    kept(&repo.root).go_back(&point.id).unwrap();
    assert_eq!(repo.read("a.txt"), "one\n");
}

#[test]
fn a_worktree_keeps_its_own_points() {
    let repo = a_shop();
    let slot = repo.worktree("slot", "work");
    let point = kept(&slot).take("in the slot").unwrap();
    fs::write(slot.join("src/cart.rs"), "slot\n").unwrap();
    repo.write("src/cart.rs", "main\n");
    kept(&slot).go_back(&point.id).unwrap();
    assert_eq!(
        fs::read_to_string(slot.join("src/cart.rs")).unwrap(),
        "one\n"
    );
    assert_eq!(repo.read("src/cart.rs"), "main\n");
    assert!(kept(&repo.root).list().unwrap().is_empty());
}

#[test]
fn links_and_permissions_come_back_and_nothing_is_written_through_a_link() {
    let repo = a_shop();
    let elsewhere = tempfile::tempdir().unwrap();
    fs::write(elsewhere.path().join("cart.rs"), "theirs\n").unwrap();
    repo.write("run.sh", "#!/bin/sh\n");
    fs::set_permissions(repo.path("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
    symlink("run.sh", repo.path("link")).unwrap();
    let point = kept(&repo.root).take("first").unwrap();
    fs::set_permissions(repo.path("run.sh"), fs::Permissions::from_mode(0o644)).unwrap();
    fs::remove_file(repo.path("link")).unwrap();
    fs::rename(repo.path("src"), repo.path("moved")).unwrap();
    symlink(elsewhere.path(), repo.path("src")).unwrap();
    kept(&repo.root).go_back(&point.id).unwrap();
    let mode = fs::metadata(repo.path("run.sh"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0o111);
    assert_eq!(
        fs::read_link(repo.path("link")).unwrap(),
        Path::new("run.sh")
    );
    assert_eq!(repo.read("src/cart.rs"), "one\n");
    let theirs = fs::read_to_string(elsewhere.path().join("cart.rs")).unwrap();
    assert_eq!(theirs, "theirs\n");
    assert!(!repo.path("moved").exists());
}

#[test]
fn old_points_go_by_themselves_and_a_deleted_session_leaves_none() {
    let repo = a_shop();
    let kept = kept(&repo.root);
    for number in 0..53 {
        repo.write("src/cart.rs", &format!("{number}\n"));
        kept.take(&format!("message {number}")).unwrap();
    }
    let left = kept.list().unwrap();
    assert_eq!(left.len(), 50);
    assert_eq!(left[0].note, "message 3");
    assert_eq!(left[49].note, "message 52");
    kept.go_back(&left[0].id).unwrap();
    assert_eq!(repo.read("src/cart.rs"), "3\n");
    kept.forget().unwrap();
    assert!(kept.list().unwrap().is_empty());
}

#[test]
fn a_made_up_session_or_point_is_refused() {
    let repo = a_shop();
    assert!(Checkpoints::of(&repo.root, "../../heads").is_err());
    kept(&repo.root).take("first").unwrap();
    for id in ["", "../main", "999", "--all"] {
        assert!(kept(&repo.root).go_back(id).is_err(), "{id}");
    }
}
