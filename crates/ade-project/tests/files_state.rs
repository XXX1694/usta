#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

use std::fs;
use std::path::Path;
use std::process::Command;

use ade_project::gates::FilesState;

type Change = fn(&Path);

fn git(folder: &Path, arguments: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
        .args(arguments)
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(done.status.success(), "{arguments:?}");
}

fn repository() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    git(folder.path(), &["init", "--quiet"]);
    fs::write(folder.path().join(".gitignore"), "build/\ngen/\n*.env\n").unwrap();
    fs::create_dir(folder.path().join("app")).unwrap();
    fs::write(folder.path().join("app/main.txt"), "one").unwrap();
    git(folder.path(), &["add", "--all"]);
    git(folder.path(), &["commit", "--quiet", "--message=start"]);
    folder
}

#[tokio::test(flavor = "multi_thread")]
async fn ignored_files_and_folders_count_too() {
    let folder = repository();
    let root = folder.path();
    let app = root.join("app");
    let mut before = FilesState::of(&app).await.unwrap();
    assert_eq!(FilesState::of(&app).await, Some(before));
    let changes: [(&str, Change); 6] = [
        ("an ignored file is new", |root| {
            fs::write(root.join("local.env"), "PORT=1").unwrap();
        }),
        ("an ignored file is edited", |root| {
            fs::write(root.join("local.env"), "PORT=8080").unwrap();
        }),
        ("an ignored folder is new", |root| {
            fs::create_dir_all(root.join("gen/deep")).unwrap();
        }),
        ("an ignored folder gets a file", |root| {
            fs::write(root.join("gen/api.rs"), "x").unwrap();
        }),
        ("a file in an ignored folder is edited", |root| {
            fs::write(root.join("gen/api.rs"), "longer").unwrap();
        }),
        ("a file deep in an ignored folder is new", |root| {
            fs::write(root.join("gen/deep/new.rs"), "x").unwrap();
        }),
    ];
    for (what, change) in changes {
        change(root);
        let after = FilesState::of(&app).await.unwrap();
        assert_ne!(after, before, "{what}");
        assert_eq!(FilesState::of(&app).await, Some(after), "{what}");
        before = after;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_inside_leaves_the_state_unknown() {
    let nested = |root: &Path| {
        let inner = root.join("vendor/inner");
        fs::create_dir_all(&inner).unwrap();
        git(&inner, &["init", "--quiet"]);
        fs::write(inner.join("a.txt"), "one").unwrap();
        inner
    };
    let untracked = repository();
    nested(untracked.path());
    assert_eq!(FilesState::of(untracked.path()).await, None);

    let linked = repository();
    let inner = nested(linked.path());
    git(&inner, &["add", "--all"]);
    git(&inner, &["commit", "--quiet", "--message=inner"]);
    git(linked.path(), &["add", "--all"]);
    git(linked.path(), &["commit", "--quiet", "--message=link"]);
    fs::write(inner.join("a.txt"), "two").unwrap();
    assert_eq!(FilesState::of(linked.path()).await, None);

    let modules = repository();
    fs::write(modules.path().join(".gitmodules"), "").unwrap();
    assert_eq!(FilesState::of(modules.path()).await, None);
    assert_eq!(FilesState::of(&modules.path().join("app")).await, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_build_makes_does_not_count_and_too_much_ignored_leaves_the_state_unknown() {
    let folder = repository();
    let root = folder.path();
    let before = FilesState::of(root).await.unwrap();
    fs::create_dir(root.join("build")).unwrap();
    fs::write(root.join("build/out"), "x").unwrap();
    assert_eq!(FilesState::of(root).await, Some(before));
    fs::create_dir(root.join("gen")).unwrap();
    for number in 0..2_100 {
        fs::write(root.join(format!("gen/{number}.rs")), "").unwrap();
    }
    assert_eq!(FilesState::of(root).await, None);
}
