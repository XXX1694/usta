use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::copies::room;
use crate::install::installer;
use crate::taken_back::{SETTINGS, tree};

const THEIRS: &str = "{ \"model\": \"opus\",\n\t\"env\": {\"TOKEN\": \"secret-of-the-person\"} }";
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn kept(home: &Path) -> usize {
    let shelf = fs::read_dir(home.join("bridge/before"));
    shelf.map_or(0, |records| records.count())
}

fn theirs_in(folder: &Path) {
    fs::create_dir_all(folder.join(".claude")).unwrap();
    fs::write(folder.join(SETTINGS), THEIRS).unwrap();
}

#[test]
fn a_folder_that_is_away_for_one_start_keeps_what_stood_in_it() {
    let (_room, room) = room();
    let (home, disk, away) = (room.join("home"), room.join("disk"), room.join("unplugged"));
    let project = disk.join("shop");
    theirs_in(&project);
    let theirs = tree(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let installed = SystemTime::now();

    let there = installer.forgets_folders_long_gone(installed + 31 * DAY);
    assert_eq!(
        there, 0,
        "a folder that is there keeps its record at any age"
    );
    fs::rename(&disk, &away).unwrap();
    assert_eq!(
        installer.forgets_folders_long_gone(installed + 31 * DAY),
        0,
        "it is missed for the first time"
    );
    fs::rename(&away, &disk).unwrap();

    installer.remove(&project).unwrap();
    assert_eq!(tree(&project), theirs, "byte for byte");
}

#[test]
fn the_thirty_days_count_from_the_start_that_first_missed_the_folder() {
    let (_room, room) = room();
    let (home, project, away) = (room.join("home"), room.join("shop"), room.join("moved"));
    theirs_in(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let missed = SystemTime::now() + 100 * DAY;
    let forgets = |after: Duration| installer.forgets_folders_long_gone(missed + after);

    fs::rename(&project, &away).unwrap();
    assert_eq!(forgets(Duration::ZERO), 0);
    assert_eq!(forgets(29 * DAY), 0);
    fs::rename(&away, &project).unwrap();
    assert_eq!(forgets(29 * DAY), 0, "it is seen again");
    fs::rename(&project, &away).unwrap();
    assert_eq!(forgets(31 * DAY), 0, "the count began anew");
    assert_eq!(forgets(60 * DAY), 0);
    assert_eq!(kept(&home), 1);
    assert_eq!(forgets(62 * DAY), 1, "gone for more than thirty days");
    assert_eq!(kept(&home), 0);
}

#[test]
fn a_folder_behind_a_closed_door_is_not_gone() {
    let (_room, room) = room();
    let (home, closed) = (room.join("home"), room.join("Documents"));
    let project = closed.join("shop");
    theirs_in(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let now = SystemTime::now();

    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
    let forgot = [31, 62].map(|days| installer.forgets_folders_long_gone(now + days * DAY));
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).unwrap();

    assert_eq!(forgot, [0, 0], "nobody saw that it is gone");
    assert_eq!(kept(&home), 1);
}
