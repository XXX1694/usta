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
fn the_thirty_days_are_the_days_on_which_a_start_missed_the_folder() {
    let (_room, room) = room();
    let (home, project, away) = (room.join("home"), room.join("shop"), room.join("moved"));
    theirs_in(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let missed = SystemTime::now() + 100 * DAY;
    let forgets = |after: u32| installer.forgets_folders_long_gone(missed + after * DAY);

    fs::rename(&project, &away).unwrap();
    assert_eq!(forgets(0), 0);
    assert_eq!(forgets(29), 0);
    fs::rename(&away, &project).unwrap();
    assert_eq!(forgets(29), 0, "it is seen again");
    fs::rename(&project, &away).unwrap();
    assert_eq!(forgets(31), 0, "the count began anew");
    let daily: Vec<usize> = (32..=61).map(forgets).collect();
    assert_eq!(daily, [0; 30], "thirty days are not more than thirty");
    assert_eq!(kept(&home), 1);
    assert_eq!(forgets(62), 1, "gone for more than thirty days");
    assert_eq!(kept(&home), 0);
}

#[test]
fn a_clock_that_jumps_ahead_between_two_starts_forgets_nothing() {
    let (_room, room) = room();
    let (home, project, away) = (room.join("home"), room.join("shop"), room.join("moved"));
    theirs_in(&project);
    let theirs = tree(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let now = SystemTime::now();

    fs::rename(&project, &away).unwrap();
    assert_eq!(installer.forgets_folders_long_gone(now), 0);
    let years_later = now + 3650 * DAY;
    assert_eq!(installer.forgets_folders_long_gone(years_later), 0);
    assert_eq!(kept(&home), 1, "one look counts a week at most");
    let weekly: Vec<usize> = (1..=3)
        .map(|week| installer.forgets_folders_long_gone(years_later + week * 7 * DAY))
        .collect();
    assert_eq!(weekly, [0; 3], "four weeks are not thirty days");
    fs::rename(&away, &project).unwrap();

    installer.remove(&project).unwrap();
    assert_eq!(tree(&project), theirs, "byte for byte");
}

#[test]
fn a_clock_that_was_ahead_and_is_put_back_counts_on_from_there() {
    let (_room, room) = room();
    let (home, project, away) = (room.join("home"), room.join("shop"), room.join("moved"));
    theirs_in(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let now = SystemTime::now();
    let forgets = |after: u32| installer.forgets_folders_long_gone(now + after * DAY);

    fs::rename(&project, &away).unwrap();
    assert_eq!(installer.forgets_folders_long_gone(now + 3650 * DAY), 0);
    let daily: Vec<usize> = (0..=30).map(forgets).collect();
    assert_eq!(
        daily, [0; 31],
        "the look with the clock put back counts nothing"
    );
    assert_eq!(forgets(31), 1, "and the record does not wait ten years");
    assert_eq!(kept(&home), 0);
}

#[test]
fn a_record_an_earlier_usta_began_to_count_is_read_and_counted_on() {
    let (_room, room) = room();
    let (home, project, away) = (room.join("home"), room.join("shop"), room.join("moved"));
    theirs_in(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let now = SystemTime::now();
    let since = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let shelf = home.join("bridge/before");
    let record = fs::read_dir(&shelf)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut noted: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&record).unwrap()).unwrap();
    noted["missed_since"] = since.into();
    fs::write(&record, noted.to_string()).unwrap();
    fs::rename(&project, &away).unwrap();

    assert_eq!(installer.forgets_folders_long_gone(now + 400 * DAY), 0);
    let noted = fs::read_to_string(&record).unwrap();
    assert!(!noted.contains("missed_since"), "{noted}");
    let weekly: Vec<usize> = (1..=4)
        .map(|week| installer.forgets_folders_long_gone(now + (400 + week * 7) * DAY))
        .collect();
    assert_eq!(
        weekly,
        [0, 0, 0, 1],
        "five looks of a week are thirty-five days"
    );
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

#[test]
fn one_look_counts_a_week_and_not_a_second_more_or_less() {
    let (_room, room) = room();
    let (home, project, away) = (room.join("home"), room.join("shop"), room.join("moved"));
    theirs_in(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let first = SystemTime::now() + DAY;
    let the_rest_of_thirty_days_in_four_looks = 23 * DAY / 4;

    fs::rename(&project, &away).unwrap();
    assert_eq!(installer.forgets_folders_long_gone(first), 0);
    let mut looked = first + 100 * DAY;
    assert_eq!(
        installer.forgets_folders_long_gone(looked),
        0,
        "a hundred days between two looks count as a week"
    );
    for _ in 0..4 {
        looked += the_rest_of_thirty_days_in_four_looks;
        let forgotten = installer.forgets_folders_long_gone(looked);
        assert_eq!(forgotten, 0, "a week and less than 23 days are not yet 30");
    }
    assert_eq!(kept(&home), 1, "thirty days to the second are not more");

    looked += Duration::from_secs(1);
    assert_eq!(installer.forgets_folders_long_gone(looked), 1);
    assert_eq!(kept(&home), 0);
}
