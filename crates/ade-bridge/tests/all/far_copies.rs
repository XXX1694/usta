use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_bridge::{Health, Installer};

use crate::copies::{copy_of, repository, room, seen_by_git};
use crate::install::installer;
use crate::taken_back::{EXCLUDE, SETTINGS, tree};

fn git(folder: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "protocol.file.allow=always"])
        .args(["-c", "user.name=a", "-c", "user.email=a@example.com"])
        .args(args)
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
}

fn comes_and_goes(installer: &Installer, project: &Path, copy: &Path, exclude: &Path) {
    let (before, beside) = (tree(project), tree(copy));
    let line = fs::read_to_string(exclude).ok();
    installer.install(project).unwrap();
    installer.install(copy).unwrap();
    assert_eq!(seen_by_git(copy), "", "git does not see the file of Usta");

    let steps = installer.would_remove(project).unwrap();
    assert_eq!(steps.copies().collect::<Vec<_>>(), [copy]);
    assert!(!steps.may_have_copies_nobody_finds());
    steps.are_done().unwrap();

    assert_eq!(installer.health(copy), Health::Missing);
    assert_eq!(fs::read_to_string(exclude).ok(), line, "the line went too");
    assert_eq!(tree(copy), beside);
    assert_eq!(tree(project), before);
}

fn bare(at: &Path, from: &Path) {
    let names = [from.display().to_string(), at.display().to_string()];
    git(from, &["clone", "-q", "--bare", &names[0], &names[1]]);
    fs::create_dir_all(at.join("info")).unwrap();
}

#[test]
fn a_copy_somebody_moved_by_hand_is_found_beside_its_old_place_and_beside_the_project() {
    for beside_the_project in [true, false] {
        let (_room, room) = room();
        let home = room.join("home");
        let (project, old) = (room.join("work/shop"), room.join("copies/one"));
        fs::create_dir_all(room.join("copies")).unwrap();
        repository(&project);
        copy_of(&project, &old, "one");
        let installer = installer(&home);
        let new: PathBuf = match beside_the_project {
            true => room.join("work/moved"),
            false => room.join("copies/moved"),
        };
        fs::rename(&old, &new).unwrap();
        comes_and_goes(&installer, &project, &new, &project.join(EXCLUDE));
    }
}

#[test]
fn a_folder_that_names_another_copy_or_none_is_not_taken_for_the_moved_one() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    let (gone, stays, other) = (room.join("gone"), room.join("stays"), room.join("other"));
    repository(&project);
    copy_of(&project, &gone, "gone");
    copy_of(&project, &stays, "stays");
    repository(&other);
    let twin = room.join("twin");
    fs::create_dir_all(&twin).unwrap();
    fs::copy(stays.join(".git"), twin.join(".git")).unwrap();
    fs::remove_dir_all(&gone).unwrap();
    let installer = installer(&home);
    for folder in [&project, &stays, &other, &twin] {
        installer.install(folder).unwrap();
    }

    let steps = installer.would_remove(&project).unwrap();
    assert_eq!(steps.copies().collect::<Vec<_>>(), [stays.as_path()]);
    steps.are_done().unwrap();
    assert_eq!(installer.health(&other), Health::Installed);
    assert_eq!(installer.health(&twin), Health::Installed);
}

#[test]
fn the_copies_of_a_bare_repository_are_left_with_it() {
    let (_room, room) = room();
    let (home, first) = (room.join("home"), room.join("first"));
    repository(&first);
    let project = room.join("shop.git");
    bare(&project, &first);
    let copy = room.join("copy");
    copy_of(&project, &copy, "one");
    let exclude = project.join("info/exclude");
    comes_and_goes(&installer(&home), &project, &copy, &exclude);
}

#[test]
fn a_folder_around_a_bare_repository_leads_its_copies_too() {
    let (_room, room) = room();
    let (home, first) = (room.join("home"), room.join("first"));
    repository(&first);
    let project = room.join("shop");
    fs::create_dir_all(&project).unwrap();
    bare(&project.join(".bare"), &first);
    fs::write(project.join(".git"), "gitdir: ./.bare\n").unwrap();
    let copy = project.join("one");
    copy_of(&project, &copy, "one");
    let exclude = project.join(".bare/info/exclude");
    comes_and_goes(&installer(&home), &project, &copy, &exclude);
}

#[test]
fn a_project_in_a_submodule_hides_its_file_and_is_left_with_its_copies() {
    let (_room, room) = room();
    let (home, part, whole) = (room.join("home"), room.join("part"), room.join("whole"));
    repository(&part);
    repository(&whole);
    let from = part.display().to_string();
    git(&whole, &["submodule", "add", "-q", &from, "part"]);
    let project = whole.join("part");
    let copy = room.join("copy");
    copy_of(&project, &copy, "one");
    let exclude = whole.join(".git/modules/part/info/exclude");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    assert_eq!(seen_by_git(&project), "");
    installer.install(&copy).unwrap();
    installer.remove(&copy).unwrap();
    let line = fs::read_to_string(&exclude).unwrap();
    assert!(line.contains(SETTINGS), "the project still needs it");
    installer.remove(&project).unwrap();
    comes_and_goes(&installer, &project, &copy, &exclude);
}

#[test]
fn a_git_folder_nobody_can_prove_is_told_and_left_alone() {
    let (_room, room) = room();
    let (home, project, apart) = (room.join("home"), room.join("shop"), room.join("apart"));
    fs::create_dir_all(&project).unwrap();
    let to = apart.display().to_string();
    git(&project, &["init", "-q", "--separate-git-dir", &to]);
    let installer = installer(&home);
    let before = tree(&apart);
    installer.install(&project).unwrap();
    let steps = installer.would_remove(&project).unwrap();
    assert!(steps.may_have_copies_nobody_finds());
    steps.are_done().unwrap();
    assert_eq!(tree(&apart), before);
    let plain = room.join("plain");
    fs::create_dir_all(&plain).unwrap();
    installer.install(&plain).unwrap();
    let steps = installer.would_remove(&plain).unwrap();
    assert!(!steps.may_have_copies_nobody_finds());
}
