use super::super::*;
use super::{Pretended, is_marked};

#[test]
fn whoever_watches_the_host_gives_back_a_marked_lid_and_no_other() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    lid.is(|told| told.brings_no_sleep = true);
    let given = gives_the_lid_back(folder.path(), &mut lid);
    assert_eq!(given, Given::NothingWasHeld);
    assert_eq!(lid.was_asked(), 0, "somebody else holds it");

    fs::write(folder.path().join(MARK), "1").unwrap();
    assert_eq!(gives_the_lid_back(folder.path(), &mut lid), Given::Back);
    assert_eq!(lid.heard(), [true]);
    let again = gives_the_lid_back(folder.path(), &mut lid);
    assert_eq!(again, Given::NothingWasHeld);
    assert_eq!(lid.was_asked(), 1);
}

#[test]
fn a_lid_whose_host_is_silent_for_five_minutes_is_given_back() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    let now = SystemTime::now();
    let soon = now + LEFT_ALONE_AFTER - Duration::from_secs(30);
    let given = gives_back_a_lid_left_alone(folder.path(), &mut lid, soon);
    assert_eq!(given, Given::StillKept);
    let before = now - LEFT_ALONE_AFTER * 12;
    let given = gives_back_a_lid_left_alone(folder.path(), &mut lid, before);
    assert_eq!(given, Given::StillKept, "a clock that was set back");
    assert_eq!(lid.heard(), [false]);
    let late = now + LEFT_ALONE_AFTER + Duration::from_secs(30);
    let given = gives_back_a_lid_left_alone(folder.path(), &mut lid, late);
    assert_eq!(given, Given::Back);
    assert_eq!(lid.heard(), [false, true]);

    assert_eq!(keeper.looks(true), LidHold::Holds, "the host was only slow");
    assert_eq!(lid.heard(), [false, true, false]);

    let mark = fs::File::options()
        .write(true)
        .open(folder.path().join(MARK));
    mark.unwrap()
        .set_modified(now - LEFT_ALONE_AFTER * 2)
        .unwrap();
    assert_eq!(keeper.looks(true), LidHold::Holds);
    let now = SystemTime::now();
    let given = gives_back_a_lid_left_alone(folder.path(), &mut lid, now);
    assert_eq!(given, Given::StillKept, "it gave a sign");
    assert_eq!(lid.heard(), [false, true, false]);
}

#[test]
fn the_watcher_gives_back_at_the_end_of_a_worker_and_only_a_silent_lid_while_it_lives() {
    let (folder, mut lid) = (tempfile::tempdir().unwrap(), Pretended::mac());
    let mut keeper = lid.kept_in(folder.path());
    assert_eq!(keeper.looks(true), LidHold::Holds);
    let now = SystemTime::now();
    let lives = watches_the_lid(folder.path(), &mut lid, Worker::Lives, now);
    assert_eq!(lives, Given::StillKept);
    assert_eq!(lid.heard(), [false], "a worker that lives keeps its lid");
    let late = now + LEFT_ALONE_AFTER + Duration::from_secs(1);
    let silent = watches_the_lid(folder.path(), &mut lid, Worker::Lives, late);
    assert_eq!(silent, Given::Back);
    assert_eq!(lid.heard(), [false, true]);

    assert_eq!(keeper.looks(true), LidHold::Holds);
    std::mem::forget(keeper);
    let ended = watches_the_lid(folder.path(), &mut lid, Worker::Ended, now);
    assert_eq!(ended, Given::Back);
    assert_eq!(lid.heard(), [false, true, false, true]);
    assert!(!is_marked(folder.path()));
    let nothing = watches_the_lid(folder.path(), &mut lid, Worker::Lives, late);
    assert_eq!(
        nothing,
        Given::NothingWasHeld,
        "no mark, nothing to wait for"
    );
}
