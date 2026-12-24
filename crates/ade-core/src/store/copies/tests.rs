use std::env;
use std::os::unix::fs::PermissionsExt as _;
use std::process::{self, Command};

use chrono::TimeDelta;

use super::*;
use crate::error::StoreTrouble;
use crate::store::migrations::{apply, of_the_past, supported_version};
use crate::store::{Store, go_back, left_aside};

const DIES: &str = "USTA_TEST_DIES_IN_THE_UPDATE";
const EARLIER: usize = 6;
const HALF_AN_UPDATE: &str = "UPDATE sessions SET title = 'half'; \
     CREATE TABLE more_than_the_memory_holds AS \
     WITH RECURSIVE every(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM every WHERE n < 8000) \
     SELECT randomblob(1000) FROM every;";

fn session(connection: &Connection, id: &str, title: &str, created_at: i64, updated_at: i64) {
    connection
        .execute(
            "INSERT INTO sessions (id, title, prompt, project_root, stage, agent_status, \
             gate_status, permission_mode, diff_added, diff_removed, diff_files, created_at, \
             updated_at) VALUES (?1, ?2, '', '/work', 'direct', 'done', 'not_run', 'default', \
             0, 0, 0, ?3, ?4)",
            params![id, title, created_at, updated_at],
        )
        .unwrap();
}

fn an_old_history(file: &Path, title: &str) {
    session(&of_the_past(file, EARLIER), title, title, 1, 1);
}

fn version(file: &Path) -> i64 {
    let connection = Connection::open(file).unwrap();
    connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

fn titles(file: &Path) -> Vec<String> {
    let connection = Connection::open(file).unwrap();
    let whole: String = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(whole, "ok");
    let mut asked = connection
        .prepare("SELECT title FROM sessions ORDER BY title")
        .unwrap();
    let titles = asked.query_map([], |row| row.get(0)).unwrap();
    titles.map(Result::unwrap).collect()
}

fn copies(file: &Path) -> Vec<PathBuf> {
    let known = Named::beside(file).into_iter();
    known.map(|copy| copy.file).collect()
}

fn hours_ago(hours: i64) -> DateTime<Utc> {
    crate::time::now() - TimeDelta::hours(hours)
}

#[test]
fn an_update_keeps_a_copy_of_the_history_as_it_was() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let written = of_the_past(&file, EARLIER);
    session(&written, "a", "Still in the log", 1, 1);
    assert!(with(&file, "-wal").exists(), "a plain copy would lose it");

    Store::open(&file).unwrap();

    let kept = copies(&file);
    assert_eq!(kept.len(), 1);
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(&folder_of(&file)), mode(&kept[0])), (0o700, 0o600));
    assert_eq!(version(&kept[0]), 6);
    assert_eq!(titles(&kept[0]), ["Still in the log"]);
    assert_eq!(version(&file), i64::from(supported_version()));
    assert_eq!(titles(&file), ["Still in the log"]);

    Store::open(&file).unwrap();
    assert_eq!(copies(&file), kept, "nothing to update, nothing to copy");
}

#[test]
fn a_new_history_is_not_copied() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    Store::open(&file).unwrap();
    assert!(!folder_of(&file).exists());
}

#[test]
fn the_three_last_copies_are_kept_and_no_file_of_the_person_is_touched() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let own = folder_of(&file);
    fs::create_dir(&own).unwrap();
    let of_the_person = [
        folder.path().join("usta-before-20261224-1815.db"),
        own.join("usta-before-20261224-1815.db"),
        own.join("other-v6-20200101-000000-000.db"),
        own.join("usta-v6-notes.db"),
    ];
    for theirs in &of_the_person {
        fs::write(theirs, "mine").unwrap();
    }
    fs::write(own.join("usta-v6-20200101-000000-000.db.part"), "half").unwrap();
    let began = hours_ago(9);
    let titled = ["one", "two", "three", "four", "five"];
    for (title, hours) in titled.into_iter().zip(1..) {
        crate::time::hold(began + TimeDelta::hours(hours));
        for ending in ["", "-wal", "-shm"] {
            remove(&with(&file, ending)).unwrap();
        }
        an_old_history(&file, title);
        Store::open(&file).unwrap();
    }

    let kept: Vec<_> = copies(&file).iter().flat_map(|copy| titles(copy)).collect();
    assert_eq!(kept, ["five", "four", "three"]);
    for theirs in &of_the_person {
        assert_eq!(fs::read_to_string(theirs).unwrap(), "mine");
    }
    assert_eq!(fs::read_dir(&own).unwrap().count(), 6);
}

#[test]
fn a_clock_that_was_set_back_does_not_cost_the_new_copy() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "0");
    let connection = Connection::open(&file).unwrap();
    for hours in 1..6 {
        let title = hours.to_string();
        session(&connection, &title, &title, 1, 1);
        before_the_update(&connection, &file, hours_ago(hours)).unwrap();
        let last = copies(&file).pop().unwrap();
        assert_eq!(titles(&last).pop(), Some(title));
    }
    assert_eq!(copies(&file).len(), 3);
}

#[test]
fn an_update_that_is_tried_again_and_again_keeps_the_older_copies() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "Fix the total");
    let connection = Connection::open(&file).unwrap();
    for hours in (1..8).rev() {
        before_the_update(&connection, &file, hours_ago(hours)).unwrap();
    }
    assert_eq!(copies(&file).len(), 1);
    session(&connection, "b", "Next", 1, 1);
    before_the_update(&connection, &file, hours_ago(0)).unwrap();
    assert_eq!(copies(&file).len(), 2);
}

#[test]
fn without_a_copy_there_is_no_update() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "Fix the total");
    fs::write(folder_of(&file), "a file where the folder should be").unwrap();

    let error = Store::open(&file).unwrap_err();

    assert!(matches!(error, StoreError::NotCopied { .. }), "{error}");
    assert_eq!(error.trouble(), StoreTrouble::NotCopied);
    assert!(error.trouble().may_pass());
    assert_eq!(version(&file), 6);
    fs::remove_file(folder_of(&file)).unwrap();
    Store::open(&file).unwrap();
    assert_eq!(copies(&file).len(), 1);
}

#[test]
fn a_disk_without_room_for_the_copy_is_left_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "Fix the total");
    let connection = Connection::open(&file).unwrap();
    let source = keep(&connection, &file, 6, u64::MAX, hours_ago(0)).unwrap_err();
    let error = StoreError::NotCopied {
        needs: u64::MAX,
        source: Box::new(source),
    };
    assert_eq!(error.trouble(), StoreTrouble::NoRoomForACopy);
    assert_eq!(fs::read_dir(folder_of(&file)).unwrap().count(), 0);
}

#[test]
fn a_kill_in_the_middle_of_an_update_loses_nothing() {
    if let Some(file) = env::var_os(DIES).map(PathBuf::from) {
        let mut connection = Connection::open(&file).unwrap();
        before_the_update(&connection, &file, crate::time::now()).unwrap();
        let steps = (0..).map(|step| match step {
            ..EARLIER => "",
            EARLIER => HALF_AN_UPDATE,
            _ => process::abort(),
        });
        apply(&mut connection, steps).unwrap();
        unreachable!("the update was to be killed");
    }
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    an_old_history(&file, "Fix the total");
    let killed = Command::new(env::current_exe().unwrap())
        .args(["--exact", std::thread::current().name().unwrap()])
        .env(DIES, &file)
        .output()
        .unwrap();
    assert_eq!(killed.status.code(), None, "it dies by a signal");
    let log = fs::metadata(with(&file, "-wal")).unwrap().len();
    assert!(log > 1_000_000, "half an update is on the disk: {log}");

    let kept = copies(&file);
    assert_eq!(kept.len(), 1);
    assert_eq!(titles(&kept[0]), ["Fix the total"]);
    assert_eq!((version(&kept[0]), version(&file)), (6, 6));
    assert_eq!(titles(&file), ["Fix the total"]);

    Store::open(&file).unwrap();
    assert_eq!(version(&file), i64::from(supported_version()));
    assert_eq!(copies(&file), kept, "the same history is copied once");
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
