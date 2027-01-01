use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ade_bridge::{BridgeError, Does, Health, Installer};
use ade_git::Checkpoints;

use crate::copies::{copy_of, repository, room};
use crate::install::installer;
use crate::taken_back::tree;

const OWN: &str = ".git/usta";
const THROWN_AWAY: &str = "usta/reverted/20270101T000000Z-1.patch";

pub fn works_in(folder: &Path, session: &str) {
    let points = Checkpoints::of(folder, session).unwrap();
    fs::write(folder.join("a.txt"), format!("changed by {session}\n")).unwrap();
    points.take("before the turn").unwrap();
    fs::write(folder.join("a.txt"), "a\n").unwrap();
}

#[test]
fn a_leave_takes_git_usta_last_and_the_project_is_as_it_was_before_usta() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let before_usta = tree(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    works_in(&project, "s-1");
    let thrown_away = project.join(".git").join(THROWN_AWAY);
    fs::create_dir_all(thrown_away.parent().unwrap()).unwrap();
    fs::write(&thrown_away, "a hunk the person threw away\n").unwrap();
    assert!(project.join(OWN).join("checkpoints/objects").is_dir());

    let plan = installer.would_remove(&project).unwrap();
    let told = plan.told();
    let last = told.last().unwrap();
    assert_eq!(
        (last.path.as_path(), last.does),
        (project.join(OWN).as_path(), Does::Removes)
    );
    assert!(plan.takes_earlier_states() && !plan.keeps_earlier_states());
    assert!(project.join(OWN).is_dir(), "a plan changes nothing");

    installer.remove(&project).unwrap();

    assert!(!project.join(OWN).exists());
    assert_eq!(tree(&project), before_usta, "byte for byte");
    assert!(!installer.would_take_something(&project));
}

#[test]
fn the_states_stay_when_the_settings_could_not_be_left() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    works_in(&project, "s-1");
    let folder = project.join(".claude");

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let failed = installer.remove(&project);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(
        matches!(failed, Err(BridgeError::NotChanged { .. })),
        "{failed:?}"
    );
    assert!(project.join(OWN).join("checkpoints/objects").is_dir());
}

#[test]
fn the_states_stay_while_git_holds_the_index_and_the_question_knows_it() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    works_in(&project, "s-1");
    fs::write(project.join(".git/index.lock"), "").unwrap();

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&project).unwrap();

    assert_eq!(installer.health(&project), Health::Missing);
    assert!(project.join(OWN).join("checkpoints/objects").is_dir());
    fs::remove_file(project.join(".git/index.lock")).unwrap();
    assert!(
        installer.would_take_something(&project),
        "a later leave takes them"
    );
    installer.remove(&project).unwrap();
    assert!(!project.join(OWN).exists());
}

#[test]
fn states_that_are_being_kept_in_the_moment_of_the_leave_stay_and_it_says_so() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    works_in(&project, "s-1");
    let plan = installer.would_remove(&project).unwrap();
    assert!(
        plan.takes_earlier_states(),
        "nobody was at work when it was asked"
    );

    let keeper = File::open(project.join(OWN).join("checkpoints.lock")).unwrap();
    keeper.lock().unwrap();
    let left = plan.are_done();

    let Err(BridgeError::StatesStay { path, .. }) = left else {
        panic!("{left:?}");
    };
    assert_eq!(path, project.join(OWN));
    assert_eq!(
        installer.health(&project),
        Health::Missing,
        "the rest is done"
    );
    assert!(!Installer::settings_path(&project).exists());
    assert!(project.join(OWN).join("checkpoints/objects").is_dir());
}

#[test]
fn a_copy_loses_its_own_states_with_the_project() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot"));
    repository(&project);
    copy_of(&project, &copy, "task");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    works_in(&project, "s-1");
    works_in(&copy, "s-2");
    let of_the_copy = project.join(".git/worktrees/slot/usta");
    assert!(of_the_copy.join("checkpoints/objects").is_dir());

    installer.remove(&project).unwrap();

    assert!(!of_the_copy.exists());
    assert!(!project.join(OWN).exists());
    assert!(
        project.join(".git/worktrees/slot/HEAD").is_file(),
        "the copy lives on"
    );
}

#[test]
fn a_git_folder_nobody_proved_keeps_what_lies_in_it() {
    let (_room, room) = room();
    let (home, project, theirs) = (room.join("home"), room.join("shop"), room.join("precious"));
    fs::create_dir_all(&project).unwrap();
    fs::create_dir_all(theirs.join("usta/photos")).unwrap();
    fs::write(theirs.join("usta/photos/one.jpg"), "theirs").unwrap();
    fs::write(theirs.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(
        project.join(".git"),
        format!("gitdir: {}\n", theirs.display()),
    )
    .unwrap();
    let installer = installer(&home);
    installer.install(&project).unwrap();

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&project).unwrap();

    assert_eq!(
        fs::read_to_string(theirs.join("usta/photos/one.jpg")).unwrap(),
        "theirs"
    );
}

#[test]
fn a_link_named_git_that_leads_to_a_folder_of_the_person_deletes_nothing_there() {
    let (_room, room) = room();
    let (home, project, theirs) = (room.join("home"), room.join("shop"), room.join("Desktop"));
    fs::create_dir_all(&project).unwrap();
    fs::create_dir_all(theirs.join("usta/src")).unwrap();
    fs::write(theirs.join("usta/src/main.rs"), "theirs").unwrap();
    std::os::unix::fs::symlink(&theirs, project.join(".git")).unwrap();
    let installer = installer(&home);
    installer.install(&project).unwrap();

    let plan = installer.would_remove(&project).unwrap();
    assert!(plan.keeps_earlier_states() && !plan.takes_earlier_states());
    installer.remove(&project).unwrap();

    let kept = fs::read_to_string(theirs.join("usta/src/main.rs")).unwrap();
    assert_eq!(kept, "theirs");
}
