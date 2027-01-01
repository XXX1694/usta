use std::fs;
use std::sync::Barrier;
use std::thread;

use ade_bridge::{BridgeError, Does, Health, Installer, Unasked};

use crate::copies::{copy_of, repository, room};
use crate::install::installer;
use crate::taken_back::{EXCLUDE, SETTINGS, tree};

const THEIRS: &str = "{ \"model\": \"opus\",\n\t\"permissions\": {\"allow\": [\"Bash(ls:*)\"]} }";

#[test]
fn a_leave_holds_against_every_install_nobody_asked_for() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    fs::create_dir_all(project.join(".claude")).unwrap();
    fs::write(project.join(SETTINGS), THEIRS).unwrap();
    let before_usta = tree(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();

    installer.goes_out_of(&project).unwrap();

    assert!(installer.was_taken_out_of(&project));
    let came = installer.installs_unasked(&project).unwrap();
    assert_eq!(came, Unasked::StaysOut);
    assert_eq!(installer.mends(&project).unwrap(), Health::Missing);
    assert_eq!(
        tree(&project),
        before_usta,
        "byte for byte, and it stays so"
    );
}

#[test]
fn the_word_outlives_the_program_and_ends_when_the_person_asks() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    installer(&home).install(&project).unwrap();
    installer(&home).goes_out_of(&project).unwrap();

    let after_a_restart = installer(&home);
    assert!(after_a_restart.was_taken_out_of(&project));
    assert_eq!(
        after_a_restart.installs_unasked(&project).unwrap(),
        Unasked::StaysOut
    );
    assert_eq!(after_a_restart.health(&project), Health::Missing);

    after_a_restart.install(&project).unwrap();

    assert!(!after_a_restart.was_taken_out_of(&project));
    assert_eq!(after_a_restart.health(&project), Health::Installed);
    let came = installer(&home).installs_unasked(&project).unwrap();
    assert_eq!(came, Unasked::Stands);
}

#[test]
fn a_copy_of_a_project_that_was_left_gets_no_file_and_no_line_in_git() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.goes_out_of(&project).unwrap();
    let excluded = fs::read_to_string(project.join(EXCLUDE)).unwrap_or_default();

    copy_of(&project, &copy, "task");
    assert!(installer.was_taken_out_of(&copy));
    assert_eq!(
        installer.installs_unasked(&copy).unwrap(),
        Unasked::StaysOut
    );

    assert!(!Installer::settings_path(&copy).exists());
    let now = fs::read_to_string(project.join(EXCLUDE)).unwrap_or_default();
    assert_eq!(now, excluded, "nothing came into the repository");
}

#[test]
fn taking_the_lines_out_without_the_word_of_the_person_is_no_leave() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();

    installer.remove(&project).unwrap();

    assert!(!installer.was_taken_out_of(&project));
    assert_eq!(
        installer.installs_unasked(&project).unwrap(),
        Unasked::Stands
    );
    assert_eq!(installer.health(&project), Health::Installed);
}

#[test]
fn a_project_that_left_usta_is_no_longer_spoken_for() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.goes_out_of(&project).unwrap();

    installer.forgets_the_leave(&project);

    assert!(!installer.was_taken_out_of(&project));
    assert_eq!(fs::read_dir(home.join("bridge/left")).unwrap().count(), 0);
}

#[test]
fn a_leave_whose_word_cannot_be_kept_changes_nothing() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let with_usta = tree(&project);
    fs::write(
        home.join("bridge/left"),
        "a file where the folder should be",
    )
    .unwrap();

    let refused = installer.goes_out_of(&project);

    let Err(BridgeError::NotKept { path, .. }) = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(path, home.join("bridge/left"));
    assert_eq!(
        tree(&project),
        with_usta,
        "the lines would come back at once"
    );
}

#[test]
fn what_an_install_tells_is_what_changed_on_the_disk() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let before = tree(&project);

    let told = installer(&home).install_told(&project).unwrap();

    let after = tree(&project);
    let mut changed: Vec<String> = after
        .iter()
        .filter(|(name, stands)| before.get(*name) != Some(stands))
        .map(|(name, _)| name.clone())
        .collect();
    changed.sort();
    let mut named: Vec<String> = told
        .iter()
        .map(|step| {
            let inside = step.path.strip_prefix(&project).unwrap();
            inside.display().to_string()
        })
        .collect();
    named.sort();
    assert_eq!(named, changed);
    assert_eq!(named, [".claude", SETTINGS, EXCLUDE]);
    let does: Vec<Does> = told.iter().map(|step| step.does).collect();
    let of_the_line = match before.contains_key(EXCLUDE) {
        true => Does::Changes,
        false => Does::Makes,
    };
    assert_eq!(does, [Does::Makes, Does::Makes, of_the_line]);
    let again = installer(&home).install_told(&project).unwrap();
    assert_eq!(again, [], "nothing is written twice");
}

#[test]
fn an_install_nobody_asked_for_never_wins_against_a_leave_at_the_same_moment() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    repository(&project);
    let installer = installer(&home);

    for round in 0..40 {
        installer.install(&project).unwrap();
        let together = Barrier::new(2);
        thread::scope(|both| {
            both.spawn(|| {
                together.wait();
                installer.goes_out_of(&project).unwrap();
            });
            both.spawn(|| {
                together.wait();
                installer.installs_unasked(&project).unwrap();
            });
        });
        let health = installer.health(&project);
        assert_eq!(health, Health::Missing, "round {round}");
        assert!(installer.was_taken_out_of(&project));
    }
}

#[test]
fn a_copy_of_a_project_that_was_left_gets_no_line_in_git_when_only_the_line_is_asked_for() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot"));
    repository(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.goes_out_of(&project).unwrap();
    copy_of(&project, &copy, "task");
    let excluded = fs::read_to_string(project.join(EXCLUDE)).unwrap_or_default();

    installer.hides_its_settings(&copy).unwrap();

    let now = fs::read_to_string(project.join(EXCLUDE)).unwrap_or_default();
    assert_eq!(now, excluded, "nothing came into the repository");
    assert_eq!(fs::read_dir(home.join("bridge/before")).unwrap().count(), 0);
}
