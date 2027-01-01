use ade_bridge::{Health, Installer, Unasked};

use crate::copies::{copy_of, repository, room};
use crate::install::installer;

#[test]
fn a_copy_that_is_a_project_of_its_own_comes_back_in_while_its_leader_stays_out() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("beside"));
    let slot = room.join("slot");
    repository(&project);
    copy_of(&project, &copy, "feature");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    installer.goes_out_of(&project).unwrap();
    installer.goes_out_of(&copy).unwrap();
    assert!(installer.was_taken_out_of(&copy));

    let told = installer.install_told(&copy).unwrap();

    assert!(!told.is_empty(), "the person asked, so it was written");
    assert_eq!(installer.health(&copy), Health::Installed);
    assert!(
        !installer.was_taken_out_of(&copy),
        "its page no longer says that Usta was taken out"
    );
    let renewed = installer.installs_unasked(&copy).unwrap();
    assert_eq!(renewed, Unasked::Stands, "and its hooks are kept up");
    assert!(
        installer.was_taken_out_of(&project),
        "nobody asked for the project that leads it"
    );
    let unasked = installer.installs_unasked(&project).unwrap();
    assert_eq!(unasked, Unasked::StaysOut);
    copy_of(&project, &slot, "task");
    assert!(
        installer.was_taken_out_of(&slot),
        "a new copy still follows its leader"
    );
    assert!(!Installer::settings_path(&project).exists());
}

#[test]
fn the_word_of_a_copy_that_came_back_in_outlives_the_program() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("beside"));
    repository(&project);
    copy_of(&project, &copy, "feature");
    installer(&home).install(&project).unwrap();
    installer(&home).goes_out_of(&project).unwrap();
    installer(&home).install(&copy).unwrap();

    let after_a_restart = installer(&home);

    assert!(!after_a_restart.was_taken_out_of(&copy));
    assert!(after_a_restart.was_taken_out_of(&project));
}

#[test]
fn installing_everywhere_ends_every_leave_in_whichever_order_the_jobs_run() {
    for leader_first in [true, false] {
        let (_room, room) = room();
        let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("beside"));
        repository(&project);
        copy_of(&project, &copy, "feature");
        let installer = installer(&home);
        installer.install(&project).unwrap();
        installer.install(&copy).unwrap();
        installer.goes_out_of(&project).unwrap();
        installer.goes_out_of(&copy).unwrap();

        let order = match leader_first {
            true => [&project, &copy],
            false => [&copy, &project],
        };
        let seen: Vec<bool> = order
            .into_iter()
            .map(|folder| {
                installer.install(folder).unwrap();
                installer.was_taken_out_of(folder)
            })
            .collect();

        assert_eq!(seen, [false, false], "each job sees its own leave ended");
        for folder in [&project, &copy] {
            assert!(!installer.was_taken_out_of(folder), "{leader_first}");
            assert_eq!(installer.health(folder), Health::Installed);
            let renewed = installer.installs_unasked(folder).unwrap();
            assert_eq!(renewed, Unasked::Stands, "{leader_first}");
        }
    }
}

#[test]
fn a_leader_that_is_left_again_takes_the_copy_that_came_back_in_along() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("beside"));
    repository(&project);
    copy_of(&project, &copy, "feature");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.goes_out_of(&project).unwrap();
    installer.install(&copy).unwrap();
    installer.install(&project).unwrap();

    installer.goes_out_of(&project).unwrap();

    assert_eq!(installer.health(&copy), Health::Missing, "its lines went");
    assert!(
        installer.was_taken_out_of(&copy),
        "and they do not come back by themselves"
    );
    let unasked = installer.installs_unasked(&copy).unwrap();
    assert_eq!(unasked, Unasked::StaysOut);
}
