use std::fs;
use std::os::unix::fs::PermissionsExt;

use ade_bridge::{BridgeError, Does, Installer, Step};

use crate::copies::{copy_of, repository, room};
use crate::install::installer;
use crate::taken_back::{EXCLUDE, tree};

#[test]
fn what_usta_wrote_is_still_to_tell_after_a_new_start_until_it_was_told_once() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);

    let told = installer(&home).install_told(&project).unwrap();

    let made = |path| Step {
        path,
        does: Does::Makes,
    };
    assert!(told.contains(&made(Installer::settings_path(&project))));
    assert!(told.iter().any(|step| step.path == project.join(EXCLUDE)));
    let after_a_new_start = installer(&home);
    assert_eq!(after_a_new_start.still_to_tell(&project), told);
    after_a_new_start.installs_unasked(&project).unwrap();
    after_a_new_start.mends(&project).unwrap();
    assert_eq!(
        after_a_new_start.still_to_tell(&project),
        told,
        "what nobody asked for tells nothing and forgets nothing"
    );

    after_a_new_start.has_told(&project).unwrap();

    assert_eq!(installer(&home).still_to_tell(&project), []);
    let again = installer(&home).install_told(&project).unwrap();
    assert_eq!(
        again,
        [],
        "nothing was written, so there is nothing to tell"
    );
    assert_eq!(installer(&home).still_to_tell(&project), []);
}

#[test]
fn a_leave_before_the_telling_gives_the_project_back_whole_and_tells_nothing_later() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let before_usta = tree(&project);
    let installer = installer(&home);
    installer.install_told(&project).unwrap();
    assert!(!installer.still_to_tell(&project).is_empty());

    installer.goes_out_of(&project).unwrap();

    assert_eq!(tree(&project), before_usta, "byte for byte");
    assert_eq!(installer.still_to_tell(&project), []);
    assert_eq!(fs::read_dir(home.join("bridge/before")).unwrap().count(), 0);
}

#[test]
fn hooks_added_to_a_file_of_the_person_are_told_as_added() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    fs::create_dir_all(project.join(".claude")).unwrap();
    let settings = Installer::settings_path(&project);
    fs::write(&settings, "{ \"model\": \"opus\" }\n").unwrap();

    installer(&home).install(&project).unwrap();

    let owed = installer(&home).still_to_tell(&project);
    let added = Step {
        path: settings,
        does: Does::Changes,
    };
    assert!(owed.contains(&added), "{owed:?}");
}

#[test]
fn a_record_that_is_written_again_keeps_what_is_still_to_tell() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot"));
    repository(&project);
    copy_of(&project, &copy, "task");
    let installer = installer(&home);
    let told = installer.install_told(&project).unwrap();
    fs::write(project.join(EXCLUDE), "").unwrap();

    let of_the_copy = installer.install_told(&copy).unwrap();

    assert!(
        of_the_copy
            .iter()
            .any(|step| step.path == project.join(EXCLUDE)),
        "the line was written anew and noted with the project: {of_the_copy:?}"
    );
    assert_eq!(installer.still_to_tell(&project), told);
    assert_eq!(installer.still_to_tell(&copy), of_the_copy);
}

#[test]
fn a_leave_that_has_to_keep_the_line_in_git_tells_nothing_of_the_install_later() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot"));
    repository(&project);
    copy_of(&project, &copy, "task");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    assert!(!installer.still_to_tell(&project).is_empty());
    let closed = copy.join(".claude");

    fs::set_permissions(&closed, fs::Permissions::from_mode(0o555)).unwrap();
    let left = installer.goes_out_of(&project);
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).unwrap();

    assert!(
        matches!(left, Err(BridgeError::NotChanged { .. })),
        "{left:?}"
    );
    assert!(
        fs::read_to_string(project.join(EXCLUDE))
            .unwrap()
            .contains(".claude"),
        "the copy still needs the line"
    );
    assert_eq!(fs::read_dir(home.join("bridge/before")).unwrap().count(), 2);
    assert_eq!(installer.still_to_tell(&project), []);
}
