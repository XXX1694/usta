use super::*;
use crate::store::{go_back, left_aside};

fn closed(file: &Path) {
    let connection = Connection::open(file).unwrap();
    connection
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
}

fn hurt(copy: &Path) {
    let mut bytes = fs::read(copy).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle..middle + 200_000].fill(0xAA);
    fs::write(copy, bytes).unwrap();
}

fn newer_with_copies(file: &Path, days: [&str; 2]) -> [PathBuf; 2] {
    Store::open(file).unwrap();
    with_much_in_it(file);
    fs::create_dir(folder_of(file)).unwrap();
    let copies = days.map(|day| {
        let copy = folder_of(file).join(format!("usta-v9-{day}-101500-000.db"));
        write(&Connection::open(file).unwrap(), &copy).unwrap();
        copy
    });
    let newer = Connection::open(file).unwrap();
    newer.pragma_update(None, "user_version", 9_999).unwrap();
    copies
}

#[test]
fn a_hurt_copy_is_not_offered_when_an_older_one_is_whole() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let [older, newest] = newer_with_copies(&file, ["20260901", "20260924"]);
    hurt(&newest);
    assert_eq!(way_back(&file).unwrap().copy.file, older);
    hurt(&older);
    assert_eq!(way_back(&file), None);
}

#[test]
fn a_copy_that_was_hurt_after_it_was_offered_moves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let [_, newest] = newer_with_copies(&file, ["20260901", "20260924"]);
    closed(&file);
    let before = fs::read(&file).unwrap();
    hurt(&newest);
    let error = go_back(&file, &newest, crate::time::now()).unwrap_err();
    assert_eq!(error.trouble(), StoreTrouble::Damaged);
    assert_eq!(fs::read(&file).unwrap(), before);
    assert_eq!(left_aside(&file), None);
    let left = |ending: &str| with(&file, ending).exists();
    assert!(!left("-new") && !left("-new-wal") && !left("-new-journal"));
}

#[test]
fn a_copy_that_cannot_be_updated_moves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    Store::open(&file).unwrap();
    closed(&file);
    let before = fs::read(&file).unwrap();
    let copy = folder.path().join("copy.db");
    of_the_past(&copy, EARLIER)
        .execute_batch("CREATE TABLE unsent (session_id TEXT)")
        .unwrap();
    assert!(go_back(&file, &copy, crate::time::now()).is_err());
    assert_eq!(fs::read(&file).unwrap(), before);
    assert_eq!(left_aside(&file), None);
    assert!(!with(&file, "-new").exists());
}

#[test]
fn what_stands_only_in_the_log_of_the_newer_history_goes_with_it() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "Fix the total");
    Store::open(&file).unwrap();
    let copy = copies(&file).remove(0);
    let newer = Connection::open(&file).unwrap();
    newer.pragma_update(None, "user_version", 9_999).unwrap();
    session(&newer, "b", "Only in the log", 1, 1);
    let log = with(&file, "-wal");
    assert!(fs::metadata(&log).unwrap().len() > 0);

    let aside = go_back(&file, &copy, crate::time::now()).unwrap();

    assert!(!log.exists(), "the copy does not get a log of another");
    assert_eq!(titles(&aside), ["Fix the total", "Only in the log"]);
    assert_eq!(titles(&file), ["Fix the total"]);
    drop(newer);
}

#[test]
fn going_back_looks_for_room_first() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "Fix the total");
    Store::open(&file).unwrap();
    let copy = copies(&file).remove(0);
    has_room(&file, &copy).unwrap();
    let error = room_beside(&file, u64::MAX).unwrap_err();
    assert_eq!(error.trouble(), StoreTrouble::NoRoomForACopy);
}

#[test]
fn a_copy_dated_in_the_future_is_older_than_one_of_today() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let days = ["20260924", "20990101"];
    let [today, _] = newer_with_copies(&file, days);
    crate::time::hold(Named::known(today.clone(), &file).unwrap().taken_at);
    assert_eq!(way_back(&file).unwrap().copy.file, today);
}

#[test]
fn an_older_usta_finds_the_way_back_from_a_newer_history() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let taken_at = hours_ago(2);
    crate::time::hold(taken_at);
    an_old_history(&file, "Fix the total");
    Store::open(&file).unwrap();
    let of_a_newer_one = folder_of(&file).join(Named::called(&file, 9_998, hours_ago(1)));
    fs::copy(&copies(&file)[0], &of_a_newer_one).unwrap();
    let newer = Connection::open(&file).unwrap();
    newer.pragma_update(None, "user_version", 9_999).unwrap();
    let later = millis(taken_at) + 60_000;
    session(&newer, "b", "Begun later", later, later);
    newer
        .execute("UPDATE sessions SET updated_at = ?1", params![later])
        .unwrap();
    drop(newer);
    Connection::open(&of_a_newer_one)
        .unwrap()
        .pragma_update(None, "user_version", 9_998)
        .unwrap();
    assert_eq!(
        Store::open(&file).unwrap_err().trouble(),
        StoreTrouble::Newer
    );

    let way = way_back(&file).unwrap();

    assert_eq!((way.copy.schema, way.copy.taken_at), (6, taken_at));
    assert_eq!((way.copy.projects, way.copy.sessions), (0, 1));
    let since = Since {
        begun: 1,
        went_on: 1,
    };
    assert_eq!(way.since, Some(since));

    let aside = go_back(&file, &way.copy.file, crate::time::now()).unwrap();

    assert_eq!(titles(&aside), ["Begun later", "Fix the total"]);
    assert_eq!(version(&aside), 9_999, "the newer one is put aside whole");
    assert_eq!(left_aside(&file), Some(aside));
    Store::open(&file).unwrap();
    assert_eq!(titles(&file), ["Fix the total"]);
    assert!(way.copy.file.exists(), "the copy stays");
    assert_eq!(copies(&file).len(), 2, "going back copies nothing again");
}

#[test]
fn a_copy_that_does_not_open_moves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    Store::open(&file).unwrap();
    assert_eq!(way_back(&file), None);
    let before = fs::read(&file).unwrap();
    let broken = folder.path().join("broken.db");
    fs::write(&broken, "only words. ".repeat(500)).unwrap();
    assert!(go_back(&file, &broken, crate::time::now()).is_err());
    assert_eq!(fs::read(&file).unwrap(), before);
    assert_eq!(left_aside(&file), None);
}

#[test]
fn a_copy_there_is_no_room_for_moves_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "Fix the total");
    Store::open(&file).unwrap();
    closed(&file);
    let before = fs::read(&file).unwrap();
    let copy = copies(&file).remove(0);
    let sparse = fs::OpenOptions::new().write(true).open(&copy).unwrap();
    sparse.set_len(1 << 45).unwrap();

    let error = go_back(&file, &copy, crate::time::now()).unwrap_err();

    assert_eq!(error.trouble(), StoreTrouble::NoRoomForACopy);
    assert_eq!(fs::read(&file).unwrap(), before);
    assert!(!with(&file, "-new").exists());
}
