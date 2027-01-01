use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

use ade_bridge::{BridgeError, Health};

use crate::copies::{copy_of, git_in, repository, room};
use crate::install::installer;
use crate::own_states::works_in;
use crate::taken_back::tree;

const KEPT: &str = "usta/checkpoints/objects/kept";

#[test]
fn git_of_a_test_begins_no_work_behind_its_back() {
    let (_room, room) = room();
    let project = room.join("shop");
    repository(&project);
    let before = tree(&project);

    let told = |key| git_in(&project, &["config", "--get", key]);

    assert_eq!(told("maintenance.auto"), "false\n");
    assert_eq!(told("gc.auto"), "0\n");
    assert!(!before.contains_key(".git/objects/maintenance.lock"));
    assert_eq!(tree(&project), before);
}

fn names_back(theirs: &Path, project: &Path) {
    fs::create_dir_all(theirs.join("usta/checkpoints/objects")).unwrap();
    fs::write(theirs.join(KEPT), "of an earlier Usta").unwrap();
    let leads_back = format!("[core]\n\tworktree = {}\n", project.display());
    fs::write(theirs.join("config"), leads_back).unwrap();
    fs::create_dir_all(project).unwrap();
    let named = format!("gitdir: {}\n", theirs.display());
    fs::write(project.join(".git"), named).unwrap();
}

fn behind_a_link(project: &Path, elsewhere: &Path) {
    repository(project);
    fs::rename(project.join(".git"), elsewhere).unwrap();
    symlink(elsewhere, project.join(".git")).unwrap();
}

#[test]
fn a_repository_without_files_keeps_a_folder_usta_never_wrote_into() {
    let (_room, room) = room();
    let (home, store) = (room.join("home"), room.join("store.git"));
    fs::create_dir_all(&store).unwrap();
    git_in(&store, &["init", "-q", "--bare"]);
    fs::create_dir_all(store.join("usta/photos")).unwrap();
    fs::write(store.join("usta/photos/one.jpg"), "theirs").unwrap();
    fs::create_dir_all(store.join("usta/checkpoints")).unwrap();
    fs::write(store.join("usta/checkpoints/list.txt"), "theirs too").unwrap();
    let installer = installer(&home);
    installer.install(&store).unwrap();
    let theirs = tree(&store.join("usta"));

    let plan = installer.would_remove(&store).unwrap();
    assert_eq!(plan.does_to(&store.join("usta")), None);
    assert!(!plan.takes_earlier_states() && !plan.keeps_earlier_states());
    installer.remove(&store).unwrap();

    assert_eq!(tree(&store.join("usta")), theirs, "byte for byte");
    assert_eq!(installer.health(&store), Health::Missing);
}

#[test]
fn a_repository_without_files_beside_its_copies_keeps_such_a_folder_too() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    let store = project.join(".bare");
    fs::create_dir_all(&store).unwrap();
    git_in(&store, &["init", "-q", "--bare"]);
    fs::write(project.join(".git"), "gitdir: ./.bare\n").unwrap();
    fs::create_dir_all(store.join("usta/checkpoints")).unwrap();
    fs::write(store.join("usta/checkpoints/list.txt"), "theirs").unwrap();
    let installer = installer(&home);
    installer.install(&project).unwrap();

    let plan = installer.would_remove(&project).unwrap();
    assert!(!plan.takes_earlier_states() && !plan.keeps_earlier_states());
    installer.remove(&project).unwrap();

    let kept = fs::read_to_string(store.join("usta/checkpoints/list.txt")).unwrap();
    assert_eq!(kept, "theirs");
}

#[test]
fn a_link_named_git_to_a_git_folder_nobody_proved_keeps_its_usta() {
    let (_room, room) = room();
    let (home, project, theirs) = (room.join("home"), room.join("shop"), room.join("kept"));
    fs::create_dir_all(&project).unwrap();
    fs::create_dir_all(theirs.join("objects")).unwrap();
    fs::write(theirs.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::create_dir_all(theirs.join("usta/checkpoints/objects")).unwrap();
    fs::write(theirs.join(KEPT), "theirs").unwrap();
    symlink(&theirs, project.join(".git")).unwrap();
    let installer = installer(&home);
    installer.install(&project).unwrap();

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&project).unwrap();

    assert_eq!(fs::read_to_string(theirs.join(KEPT)).unwrap(), "theirs");
}

#[test]
fn a_real_repository_behind_a_link_keeps_its_points_until_it_names_the_project_back() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    let elsewhere = room.join("elsewhere.git");
    behind_a_link(&project, &elsewhere);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    works_in(&project, "s-1");
    assert!(elsewhere.join("usta/checkpoints/objects").is_dir());

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&project).unwrap();
    assert!(elsewhere.join("usta/checkpoints/objects").is_dir());

    let leads_back = project.display().to_string();
    git_in(&project, &["config", "core.worktree", &leads_back]);
    installer.install(&project).unwrap();
    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.takes_earlier_states() && !plan.keeps_earlier_states());
    installer.remove(&project).unwrap();

    assert!(!elsewhere.join("usta").exists());
    assert!(elsewhere.join("HEAD").is_file(), "the repository lives on");
}

#[test]
fn a_folder_with_a_head_and_no_objects_is_no_git_folder_whatever_leads_back_from_it() {
    let (_room, room) = room();
    let (home, project, theirs) = (room.join("home"), room.join("shop"), room.join("kept"));
    names_back(&theirs, &project);
    fs::write(theirs.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    let installer = installer(&home);
    installer.install(&project).unwrap();

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&project).unwrap();

    assert!(theirs.join(KEPT).is_file());
}

#[test]
fn a_folder_with_objects_and_no_head_is_no_git_folder_either() {
    let (_room, room) = room();
    let (home, project, theirs) = (room.join("home"), room.join("shop"), room.join("kept"));
    names_back(&theirs, &project);
    fs::create_dir_all(theirs.join("objects")).unwrap();
    let installer = installer(&home);
    installer.install(&project).unwrap();

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&project).unwrap();

    assert!(theirs.join(KEPT).is_file());
}

#[test]
fn a_git_file_that_names_the_note_of_another_copy_keeps_the_points_of_that_copy() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot"));
    let pretender = room.join("pretender");
    repository(&project);
    copy_of(&project, &copy, "task");
    works_in(&copy, "s-2");
    let of_the_copy = project.join(".git/worktrees/slot/usta");
    assert!(of_the_copy.join("checkpoints/objects").is_dir());
    fs::create_dir_all(&pretender).unwrap();
    fs::copy(copy.join(".git"), pretender.join(".git")).unwrap();
    let installer = installer(&home);
    installer.install(&pretender).unwrap();

    let plan = installer.would_remove(&pretender).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&pretender).unwrap();

    assert!(of_the_copy.join("checkpoints/objects").is_dir());
}

#[test]
fn the_states_of_the_project_stay_when_a_copy_could_not_be_left() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot"));
    repository(&project);
    copy_of(&project, &copy, "task");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    works_in(&project, "s-1");
    works_in(&copy, "s-2");
    let closed = copy.join(".claude");

    fs::set_permissions(&closed, fs::Permissions::from_mode(0o555)).unwrap();
    let failed = installer.remove(&project);
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(
        matches!(failed, Err(BridgeError::NotChanged { .. })),
        "{failed:?}"
    );
    assert!(project.join(".git/usta/checkpoints/objects").is_dir());
    let of_the_copy = project.join(".git/worktrees/slot/usta");
    assert!(of_the_copy.join("checkpoints/objects").is_dir());
}

#[test]
fn a_file_usta_never_wrote_beside_its_points_keeps_the_folder_and_the_leave_says_so() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    works_in(&project, "s-1");
    let own = project.join(".git/usta");
    let theirs = own.join("notes.txt");
    fs::write(&theirs, "what I must not lose").unwrap();
    let before = tree(&own);

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    assert_eq!(plan.does_to(&own), None, "the question counts no such step");
    let left = installer.remove(&project);

    let Err(BridgeError::HoldsMore { path, stranger }) = left else {
        panic!("{left:?}");
    };
    assert_eq!((path, stranger), (own.clone(), theirs));
    assert_eq!(tree(&own), before, "byte for byte");
    assert_eq!(
        installer.health(&project),
        Health::Missing,
        "the rest is done"
    );
    assert!(
        !installer.would_take_something(&project),
        "nothing is left that a leave could take"
    );
}
