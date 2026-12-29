use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

use ade_bridge::{BridgeError, Installer};
use ade_core::time;
use chrono::TimeDelta;

use crate::copies::{copy_of, repository, room, seen_by_git};
use crate::install::installer;
use crate::own_process::ran_in_its_own_process;
use crate::taken_back::{EXCLUDE, SETTINGS, tree};

const PATIENCE: Duration = Duration::from_secs(20);

#[test]
fn a_leave_that_fails_at_the_settings_file_has_not_taken_the_line_in_git() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let folder = project.join(".claude");

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let failed = installer.remove(&project);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(failed.is_err(), "the folder was closed");
    assert!(Installer::settings_path(&project).exists());
    let seen = seen_by_git(&project);
    assert_eq!(seen, "", "the file of Usta stays and git sees it");
}

#[test]
fn a_line_the_person_writes_after_a_copy_left_is_not_taken_for_ustas() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("alone"));
    repository(&project);
    copy_of(&project, &copy, "alone");
    let installer = installer(&home);
    installer.install(&copy).unwrap();
    installer.remove(&copy).unwrap();
    let exclude = project.join(EXCLUDE);
    let stood = fs::read_to_string(&exclude).unwrap_or_default();
    let theirs = format!("{stood}{SETTINGS}\n");
    fs::write(&exclude, &theirs).unwrap();

    installer.install(&project).unwrap();
    installer.remove(&project).unwrap();

    let left = fs::read_to_string(&exclude).unwrap();
    assert_eq!(left, theirs, "the person wrote that line, not Usta");
}

#[test]
fn a_leave_that_finds_the_git_folder_held_gives_up_and_names_it() {
    if ran_in_its_own_process() {
        return;
    }
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let with_usta = tree(&project);
    let held_by_another_usta = File::open(project.join(".git")).unwrap();
    held_by_another_usta.lock().unwrap();

    let leave = {
        let (installer, project) = (installer.clone(), project.clone());
        std::thread::spawn(move || installer.remove(&project))
    };
    let begun = Instant::now();
    while !leave.is_finished() {
        let waits = begun.elapsed();
        assert!(waits < PATIENCE, "the leave still waits after {waits:?}");
        time::goes_ahead_for_all(TimeDelta::minutes(1));
        std::thread::yield_now();
    }

    let gave_up = leave.join().unwrap().unwrap_err();
    assert!(
        matches!(&gave_up, BridgeError::Held { door } if *door == project.join(".git")),
        "{gave_up}"
    );
    assert_eq!(tree(&project), with_usta, "nothing was changed meanwhile");
    drop(held_by_another_usta);
    installer.remove(&project).unwrap();
    assert!(!Installer::settings_path(&project).exists());
}
