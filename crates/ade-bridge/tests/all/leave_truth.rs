use std::fs;
use std::os::unix::fs::PermissionsExt;

use ade_bridge::{Does, Installer};

use crate::copies::{copy_of, repository, room, seen_by_git};
use crate::install::installer;
use crate::taken_back::{EXCLUDE, SETTINGS};

#[test]
fn a_persons_empty_file_without_a_record_is_not_deleted() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    fs::remove_dir_all(home.join("bridge/before")).unwrap();

    let in_the_copy = Installer::settings_path(&copy);
    let in_the_project = Installer::settings_path(&project);
    let steps = installer.would_remove(&project).unwrap();
    assert_eq!(
        steps.does_to(&in_the_copy),
        Some(Does::Changes),
        "without a record the empty file stays"
    );
    assert_eq!(
        steps.does_to(&in_the_project),
        Some(Does::Changes),
        "the same for the project itself"
    );
    steps.are_done().unwrap();

    for path in [&in_the_copy, &in_the_project] {
        assert!(
            path.exists(),
            "the person's file was kept: {}",
            path.display()
        );
        let left = fs::read_to_string(path).unwrap();
        assert_eq!(left.trim(), "{}", "empty object left at {}", path.display());
    }
}

#[test]
fn a_file_usta_made_still_goes_when_the_record_says_so() {
    let home = tempfile::tempdir().unwrap();
    let project = crate::taken_back::project_with(&[]);
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();

    installer.remove(project.path()).unwrap();

    assert!(!Installer::settings_path(project.path()).exists());
    assert!(!project.path().join(".claude").exists());
}

#[test]
fn an_unread_copy_is_named_before_the_leave() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    let in_the_copy = Installer::settings_path(&copy);

    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o000)).unwrap();
    let steps = installer.would_remove(&project).unwrap();
    assert_eq!(steps.unread_copies(), std::slice::from_ref(&copy));
    assert!(
        !steps.copies().any(|root| root == copy),
        "an unread copy is not also counted as a planned leave"
    );
    assert!(steps.keeps_its_own_line_in_git());
    steps.are_done().unwrap();
    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o644)).unwrap();

    assert!(in_the_copy.exists());
    assert_eq!(seen_by_git(&copy), "", "still hidden while unread");
}

#[test]
fn an_unread_copy_that_is_also_a_project_is_planned_once() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    let in_the_copy = Installer::settings_path(&copy);
    let roots = [project.clone(), copy.clone()];

    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o000)).unwrap();
    let plans = installer.would_remove_all(&roots);
    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o644)).unwrap();

    assert_eq!(
        plans.len(),
        1,
        "an unread copy that is also a project is covered once"
    );
    let steps = plans[0].as_ref().unwrap();
    assert_eq!(steps.unread_copies(), std::slice::from_ref(&copy));
    assert_eq!(
        steps.stands_for(&roots),
        2,
        "both projects stay in the title"
    );
}

#[test]
fn a_failed_install_into_a_copy_still_notes_the_line_the_host_would_write() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let folder = copy.join(".claude");
    fs::create_dir_all(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();

    let failed = installer.install(&copy);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(failed.is_err());

    installer.hides_its_settings(&copy).unwrap();
    let exclude = fs::read_to_string(project.join(EXCLUDE)).unwrap();
    assert!(exclude.contains(SETTINGS), "{exclude}");

    fs::remove_dir_all(&folder).unwrap();
    installer.remove(&project).unwrap();
    let left = fs::read_to_string(project.join(EXCLUDE)).unwrap_or_default();
    assert!(
        !left.contains(SETTINGS),
        "the noted line leaves with the project: {left}"
    );
}

#[test]
fn a_shelf_that_cannot_be_written_names_the_data_folder() {
    let home = tempfile::tempdir().unwrap();
    let project = crate::taken_back::project_with(&[(EXCLUDE, "# mine\n"), (SETTINGS, "{}")]);
    let installer = installer(home.path());
    let shelf = home.path().join("bridge/before");
    fs::create_dir_all(shelf.parent().unwrap()).unwrap();
    fs::write(&shelf, "not a folder").unwrap();

    let failed = installer.install(project.path()).unwrap_err().to_string();
    assert!(failed.contains("could not be kept aside"), "{failed}");
    assert!(
        failed.contains(shelf.to_string_lossy().as_ref()),
        "names the data folder, not the settings file: {failed}"
    );
}
