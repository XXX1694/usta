#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use ade_core::Moment;
use ade_git::{Apart, ChangeKind, Checkpoints, Stand};

use crate::support::{Repo, git};

const SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

fn kept(folder: &Path) -> Checkpoints {
    Checkpoints::of(folder, SESSION).unwrap()
}

fn a_shop() -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "node_modules/\n.env\n");
    repo.write("app/src/cart.rs", "one\n");
    repo.write("app/src/old.rs", "old\n");
    repo.commit_all("shop");
    repo.git(&["tag", "v1"]);
    repo.write("node_modules/left-pad/index.js", "pad\n");
    repo.write(".env", "KEY=1\n");
    repo
}

fn whole(repo: &Repo) -> (String, Vec<(String, Vec<u8>)>) {
    let git = [
        vec!["status", "--porcelain=v2", "--branch", "--ignored"],
        vec!["ls-files", "--stage"],
        vec!["for-each-ref"],
        vec!["worktree", "list"],
        vec!["count-objects"],
    ];
    let git: String = git.iter().map(|it| repo.git(it)).collect();
    let mut files = Vec::new();
    let mut folders = vec![repo.root.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            match entry.file_type().unwrap().is_dir() {
                true if path.ends_with(".git") => {}
                true => folders.push(path),
                false => files.push((path.display().to_string(), fs::read(&path).unwrap())),
            }
        }
    }
    files.sort();
    (git, files)
}

fn two_turns(repo: &Repo) -> Vec<Stand> {
    let kept = kept(&repo.root);
    kept.take("Add coupons").unwrap();
    repo.write("app/src/cart.rs", "two\n");
    repo.write("app/src/new.rs", "new and never added\n");
    fs::remove_file(repo.path("app/src/old.rs")).unwrap();
    kept.mark(Moment::After).unwrap();
    kept.take("Only a question").unwrap();
    kept.mark(Moment::After).unwrap();
    repo.write("app/src/cart.rs", "by hand\n");
    kept.holds_the_stands().unwrap()
}

#[test]
fn equal_states_are_one_and_the_last_is_what_lies_there_now() {
    let repo = a_shop();
    let stands = two_turns(&repo);
    let points: Vec<usize> = stands.iter().map(|stand| stand.points.len()).collect();
    assert_eq!(points, [1, 3, 0]);
    let none = Checkpoints::of(&repo.root, "nobody").unwrap();
    assert!(none.stands().unwrap().is_empty());
    let counted = kept(&repo.root);
    let counted = counted.counted_between(&stands[0].tree, &stands[1].tree);
    assert_eq!(counted.unwrap().len(), 3);
    let edits = kept(&repo.root);
    let edits = edits.edits_between(&stands[0].tree, &stands[1].tree);
    let told: Vec<(String, ChangeKind, u32, u32)> = edits
        .unwrap()
        .into_iter()
        .map(|file| (file.path, file.kind, file.added, file.removed))
        .collect();
    let file = |name: &str| format!("app/src/{name}");
    let wanted = [
        (file("cart.rs"), ChangeKind::Modified, 1, 1),
        (file("new.rs"), ChangeKind::Added, 1, 0),
        (file("old.rs"), ChangeKind::Deleted, 0, 1),
    ];
    assert_eq!(told, wanted);
}

#[test]
fn the_edits_between_two_points_are_found_by_their_names() {
    let repo = a_shop();
    let stands = two_turns(&repo);
    let kept = kept(&repo.root);
    let trees = kept.edits_between(&stands[0].tree, &stands[1].tree);
    let name = |at: usize| stands[at].points[0].id.as_str();
    let points = kept.edits_between_points(name(0), name(1)).unwrap();
    assert_eq!(points.len(), 3);
    assert_eq!(points, trees.unwrap());
    assert!(kept.edits_between_points(name(0), "HEAD").is_err());
}

#[test]
fn a_copy_shows_every_state_and_the_folder_of_the_person_stays_as_it_was() {
    let repo = a_shop();
    let stands = two_turns(&repo);
    let before = whole(&repo);
    let home = repo.base.join("apart");
    let mut apart = Apart::begin(&kept(&repo.root), &repo.path("app"), &home).unwrap();
    let place = apart.place().to_path_buf();
    let work = apart.folder().parent().unwrap().to_path_buf();
    let read = |name: &str| fs::read_to_string(work.join(name)).ok();
    let now = stands.last().unwrap();
    apart.lays(now).unwrap();
    apart.brings(now, &AtomicBool::new(false)).unwrap();
    assert!(apart.folder().ends_with("work/app"));
    assert_eq!(read("app/src/cart.rs").as_deref(), Some("by hand\n"));
    assert_eq!(read(".env").as_deref(), Some("KEY=1\n"));
    assert_eq!(
        read("node_modules/left-pad/index.js").as_deref(),
        Some("pad\n")
    );
    let mode = fs::metadata(&home).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);

    fs::write(work.join("app/src/cart.rs"), "a check wrote here\n").unwrap();
    fs::write(work.join("app/left.snap"), "a check left this\n").unwrap();
    apart.lays(&stands[0]).unwrap();
    assert_eq!(read("app/src/cart.rs").as_deref(), Some("one\n"));
    assert_eq!(read("app/src/old.rs").as_deref(), Some("old\n"));
    assert_eq!(
        (read("app/src/new.rs"), read("app/left.snap")),
        (None, None)
    );
    assert_eq!(read(".env").as_deref(), Some("KEY=1\n"));
    assert_eq!(git(&work, &["describe", "--tags"]), "v1");
    assert_eq!(git(&work, &["status", "--porcelain"]), "");

    apart.lays(&stands[1]).unwrap();
    assert_eq!(
        read("app/src/new.rs").as_deref(),
        Some("new and never added\n")
    );
    assert_eq!(read("app/src/old.rs"), None);
    assert_eq!(whole(&repo), before);

    let deep = work.join("node_modules/closed");
    fs::create_dir(&deep).unwrap();
    fs::write(deep.join("file"), "x").unwrap();
    fs::set_permissions(&deep, fs::Permissions::from_mode(0o500)).unwrap();
    drop(apart);
    assert!(!place.exists());
    assert_eq!(fs::read_dir(&home).unwrap().count(), 0);
    kept(&repo.root).lets_the_stands_go().unwrap();
    assert_eq!(whole(&repo), before);
}

#[test]
fn a_link_into_the_project_leads_into_the_copy_and_what_is_gone_is_named() {
    let repo = a_shop();
    repo.write(".gitignore", "node_modules/\n.env*\nlink\n");
    repo.write(".env.local", "KEY=2\n");
    symlink(repo.path("app/src"), repo.path("node_modules/shop")).unwrap();
    symlink("/usr/share", repo.path("link")).unwrap();
    let stands = two_turns(&repo);
    fs::remove_file(repo.path(".env.local")).unwrap();
    let home = repo.base.join("apart");
    let mut apart = Apart::begin(&kept(&repo.root), &repo.root, &home).unwrap();
    let now = kept(&repo.root).holds_the_stands().unwrap().pop().unwrap();
    apart.lays(&now).unwrap();
    apart.brings(&now, &AtomicBool::new(false)).unwrap();
    let leads = fs::read_link(apart.folder().join("node_modules/shop")).unwrap();
    assert_eq!(leads, apart.folder().join("app/src"));
    assert_eq!(apart.lacks(&stands[0]), [".env.local", "link"]);
    assert!(apart.skipped().is_empty(), "a link is lacking, not short");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn what_there_is_no_room_for_without_clones_is_named() {
    let repo = a_shop();
    repo.write(".gitignore", "node_modules/\ndata/\n");
    repo.write("data/small.json", "{}\n");
    let large = fs::File::create(repo.path("data/large.bin")).unwrap();
    large.set_len(201 << 20).unwrap();
    two_turns(&repo);
    let home = repo.base.join("apart");
    let mut apart = Apart::begin(&kept(&repo.root), &repo.root, &home).unwrap();
    let now = kept(&repo.root).holds_the_stands().unwrap().pop().unwrap();
    apart.lays(&now).unwrap();
    apart.brings(&now, &AtomicBool::new(false)).unwrap();
    assert!(apart.folder().join("data/small.json").exists());
    assert!(!apart.folder().join("data/large.bin").exists());
    assert_eq!(apart.skipped(), ["data/"]);
}

#[test]
fn a_python_of_the_project_works_on_the_files_of_the_copy() {
    let repo = a_shop();
    repo.write(".gitignore", ".venv/\n");
    let root = repo.root.display().to_string();
    let packages = ".venv/lib/python3.12/site-packages";
    let named = [
        (
            ".venv/pyvenv.cfg".to_owned(),
            format!("command = python -m venv {root}/.venv\n"),
        ),
        (
            ".venv/bin/pytest".to_owned(),
            format!("#!{root}/.venv/bin/python\nrun()\n"),
        ),
        (format!("{packages}/shop.pth"), format!("{root}/app/src\n")),
        (
            format!("{packages}/__editable___shop.py"),
            format!("MAP = {{'shop': '{root}/app'}}\n"),
        ),
    ];
    for (name, text) in &named {
        repo.write(name, text);
    }
    let foreign = format!("{packages}/other.py");
    repo.write(&foreign, &format!("# {root}\n"));
    two_turns(&repo);
    let before = whole(&repo);
    let home = repo.base.join("apart");
    let mut apart = Apart::begin(&kept(&repo.root), &repo.root, &home).unwrap();
    let now = kept(&repo.root).holds_the_stands().unwrap().pop().unwrap();
    apart.lays(&now).unwrap();
    apart.brings(&now, &AtomicBool::new(false)).unwrap();
    let work = apart.folder().display().to_string();
    for (name, text) in &named {
        let here = fs::read_to_string(apart.folder().join(name)).unwrap();
        assert_eq!(here, text.replace(&root, &work), "{name}");
    }
    let same = fs::read_to_string(apart.folder().join(&foreign)).unwrap();
    assert_eq!(
        same,
        format!("# {root}\n"),
        "only what leads there is changed"
    );
    drop(apart);
    kept(&repo.root).lets_the_stands_go().unwrap();
    assert_eq!(whole(&repo), before);
}

#[test]
fn a_copy_somebody_left_is_cleared_and_one_in_use_is_not() {
    let repo = a_shop();
    two_turns(&repo);
    let home = repo.base.join("apart");
    let apart = Apart::begin(&kept(&repo.root), &repo.root, &home).unwrap();
    fs::create_dir_all(home.join("1-1/work")).unwrap();
    fs::write(home.join("1-1.lock"), "").unwrap();
    Apart::clears_what_was_left(&home);
    assert!(!home.join("1-1").exists() && !home.join("1-1.lock").exists());
    assert!(apart.place().exists());
}
