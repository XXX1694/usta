use std::cell::RefCell;
use std::fs;
use std::io;
use std::ops::Range;
use std::os::unix::fs::{MetadataExt as _, symlink};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use ade_files::{Basis, Draft, Drafts, Ends, Found, Left, Meeting, Now, at_start, meet};

use crate::support::{Room, names, opened, put, run};

const DAY: Duration = Duration::from_secs(86_400);

fn keep(drafts: &Drafts, path: &Path, basis: &Basis, text: &str) -> bool {
    let draft = Draft {
        path,
        text,
        basis,
        cursors: &[Range { start: 1, end: 3 }],
    };
    drafts.keep(drafts.next(), &draft).unwrap()
}

fn draft_of(room: &Room, name: &str, bytes: &[u8], text: &str) -> PathBuf {
    let path = room.file(name, bytes);
    let basis = Basis::found(&opened(&path));
    assert!(keep(&room.drafts(), &path, &basis, text));
    path
}

fn only(room: &Room) -> Left {
    let mut left = room.drafts().left();
    assert_eq!(left.len(), 1);
    left.remove(0)
}

fn files(room: &Room) -> Vec<String> {
    let all = names(&room.data().join("drafts")).into_iter();
    all.filter(|name| name != "lock").collect()
}

#[test]
fn unsaved_text_is_there_after_a_restart_with_all_that_belongs_to_it() {
    let room = Room::new();
    let bytes = b"\xEF\xBB\xBFone\r\ntwo\r\n";
    let path = draft_of(&room, "total.txt", bytes, "one\nmine: \u{1f389}\n\n");
    let left = only(&room);
    assert_eq!(left.path, path);
    assert_eq!(left.text, "one\nmine: \u{1f389}\n\n");
    assert_eq!(&*left.basis.text, "one\ntwo\n");
    assert_eq!(
        (left.basis.form.bom, left.basis.form.ends),
        (true, Ends::Crlf)
    );
    assert_eq!(left.cursors, [Range { start: 1, end: 3 }]);
    assert!(left.at.elapsed().unwrap() < DAY);
    assert!(matches!(left.now, Now::AsItWas));
    assert_eq!(room.drafts().of(&path).unwrap().text, left.text);
    assert_eq!(fs::read(&path).unwrap(), bytes, "the file is not touched");
}

#[test]
fn a_draft_that_is_on_the_disk_already_goes() {
    let room = Room::new();
    let path = draft_of(&room, "total.txt", b"one\n", "two\n");
    fs::write(&path, b"two\n").unwrap();
    assert!(room.drafts().left().is_empty());
    assert!(files(&room).is_empty());
    draft_of(&room, "total.txt", b"one\n", "one\n");
    assert!(room.drafts().of(&path).is_none());
    assert!(files(&room).is_empty());
}

#[test]
fn a_file_changed_meanwhile_meets_the_draft_as_it_did_before() {
    let room = Room::new();
    let path = draft_of(&room, "total.txt", b"one\ntwo\n", "one\nmine\n");
    fs::write(&path, b"one\ntheirs\n").unwrap();
    let left = only(&room);
    let Now::Changed(Found::Text(now)) = &left.now else {
        panic!("{:?}", left.now);
    };
    let meeting = meet(&left.basis.text, &left.text, &now.text);
    assert!(matches!(meeting, Meeting::Clash(clash) if clash.places().count() == 1));
    fs::write(&path, b"\0\0").unwrap();
    assert!(matches!(only(&room).now, Now::Changed(Found::Binary(2))));
}

#[test]
fn the_draft_of_a_file_that_is_gone_stays() {
    let room = Room::new();
    let path = draft_of(&room, "total.txt", b"one\n", "mine\n");
    fs::remove_file(&path).unwrap();
    assert!(matches!(only(&room).now, Now::Missing));
    assert_eq!(room.drafts().of(&path).unwrap().text, "mine\n");
}

#[test]
fn a_draft_whose_text_before_is_lost_or_damaged_is_offered_all_the_same() {
    for damaged in [None, Some("something else\n")] {
        let room = Room::new();
        let path = draft_of(&room, "total.txt", b"one\ntwo\n", "an unsaved hour\n");
        let name = files(&room)
            .into_iter()
            .find(|name| name.ends_with(".base"));
        let base = room.data().join("drafts").join(name.unwrap());
        match damaged {
            Some(text) => fs::write(&base, text).unwrap(),
            None => fs::remove_file(&base).unwrap(),
        }
        let left = only(&room);
        assert_eq!((&*left.text, &*left.basis.text), ("an unsaved hour\n", ""));
        let Now::Changed(Found::Text(now)) = &left.now else {
            panic!("{:?}", left.now);
        };
        let meeting = meet(&left.basis.text, &left.text, &now.text);
        assert!(matches!(meeting, Meeting::Clash(_)));
        fs::write(&path, b"an unsaved hour\n").unwrap();
        assert!(room.drafts().left().is_empty());
    }
}

#[test]
fn of_a_private_file_nothing_unsaved_is_written() {
    let room = Room::new();
    let path = room.file(".env", b"KEY=one\n");
    let link = room.project().join("settings.txt");
    symlink(".env", &link).unwrap();
    for path in [&path, &link] {
        let basis = Basis::found(&opened(path));
        assert!(!keep(&room.drafts(), path, &basis, "KEY=two\n"));
    }
    assert!(room.drafts().left().is_empty());
    assert!(!room.data().exists());
}

#[test]
fn a_late_write_does_not_bring_a_forgotten_draft_back() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let basis = Basis::found(&opened(&path));
    let drafts = room.drafts();
    let draft = |text| Draft {
        path: &path,
        text,
        basis: &basis,
        cursors: &[],
    };
    let (first, second, saved, later) =
        (drafts.next(), drafts.next(), drafts.next(), drafts.next());
    drafts.keep(second, &draft("newer\n")).unwrap();
    drafts.keep(first, &draft("older\n")).unwrap();
    assert_eq!(only(&room).text, "newer\n");
    drafts.forget(saved, &path);
    drafts.keep(second, &draft("newer\n")).unwrap();
    assert!(files(&room).is_empty());
    drafts
        .keep(later, &draft("typed after the save\n"))
        .unwrap();
    drafts.forget(saved, &path);
    assert_eq!(only(&room).text, "typed after the save\n");
}

#[test]
fn a_draft_goes_along_with_its_file_and_with_its_folder() {
    let room = Room::new();
    let folder = room.project().join("lib");
    fs::create_dir(&folder).unwrap();
    let path = draft_of(&room, "lib/total.txt", b"one\n", "mine\n");
    let drafts = room.drafts();
    let late = drafts.next();
    let moved = room.project().join("src");
    fs::rename(&folder, &moved).unwrap();
    assert_eq!(drafts.go_along(&folder, &moved).unwrap(), 1);
    let new = moved.join("total.txt");
    let left = drafts.of(&new).unwrap();
    assert_eq!((left.path.as_path(), left.text.as_str()), (&*new, "mine\n"));
    assert_eq!(&*left.basis.text, "one\n");
    assert!(matches!(left.now, Now::AsItWas));
    assert!(drafts.of(&path).is_none());
    let old = Draft {
        path: &path,
        text: "older\n",
        basis: &left.basis,
        cursors: &[],
    };
    drafts.keep(late, &old).unwrap();
    drafts.forget(drafts.next(), &path);
    assert_eq!(only(&room).text, "mine\n", "a late write stays out");
    assert_eq!(&*only(&room).basis.text, "one\n");
    assert!(drafts.has_any_under(&moved) && drafts.has_any_under(&new));
    assert!(!drafts.has_any_under(&folder));
}

#[test]
fn the_text_before_is_written_once_for_many_drafts() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let drafts = room.drafts();
    let basis = Basis::found(&opened(&path));
    keep(&drafts, &path, &basis, "a\n");
    let base = || {
        let folder = room.data().join("drafts");
        let name = files(&room)
            .into_iter()
            .find(|name| name.ends_with(".base"));
        let known = fs::metadata(folder.join(name.unwrap())).unwrap();
        (known.ino(), known.mtime_nsec())
    };
    let before = base();
    keep(&drafts, &path, &basis, "b\n");
    assert_eq!(base(), before);
    let saved = put(&path, &opened(&path), "b\n", &room.kept()).unwrap();
    let basis = basis.saved("b\n".into(), saved.stamp);
    keep(&drafts, &path, &basis, "c\n");
    assert_eq!(files(&room).len(), 2, "one draft and one text before");
    assert_eq!(&*only(&room).basis.text, "b\n");
}

#[test]
fn it_is_written_half_a_second_after_a_pause_and_every_two_seconds() {
    let began = Instant::now();
    let after = |millis| began + Duration::from_millis(millis);
    assert_eq!(Drafts::due(began, began), after(500));
    assert_eq!(Drafts::due(began, after(900)), after(1_400));
    assert_eq!(Drafts::due(began, after(1_900)), after(2_000));
}

fn make_older(room: &Room, days: u32) {
    let folder = room.data().join("drafts");
    for name in files(room).iter().filter(|name| name.ends_with(".draft")) {
        let file = fs::File::options()
            .write(true)
            .open(folder.join(name))
            .unwrap();
        file.set_modified(SystemTime::now() - DAY * days).unwrap();
    }
}

#[test]
fn a_draft_of_a_month_goes_to_the_bin_under_a_name_one_knows() {
    let room = Room::new();
    let path = draft_of(&room, "счёт.txt", b"one\n", "mine\n");
    let thrown = RefCell::new(Vec::new());
    let bin = |file: &Path| {
        let name = file.file_name().unwrap().to_str().unwrap().to_owned();
        thrown.borrow_mut().push((name, fs::read_to_string(file)?));
        fs::remove_file(file)
    };
    make_older(&room, 29);
    assert_eq!(room.drafts().tidy(bin), 0);
    make_older(&room, 31);
    let refused = |_: &Path| Err(io::ErrorKind::PermissionDenied.into());
    assert_eq!(room.drafts().tidy(refused), 0);
    assert_eq!(room.drafts().of(&path).unwrap().text, "mine\n");
    make_older(&room, 31);
    assert_eq!(room.drafts().tidy(bin), 1);
    let wanted = ("счёт (unsaved).txt".to_owned(), "mine\n".to_owned());
    assert_eq!(*thrown.borrow(), [wanted]);
    assert!(files(&room).is_empty());
}

#[test]
fn above_two_hundred_megabytes_the_oldest_drafts_go_first() {
    let room = Room::new();
    let long = "z".repeat(90 * 1024 * 1024);
    for name in ["a.txt", "b.txt", "c.txt"] {
        draft_of(&room, name, b"", &long);
        make_older(&room, 1);
    }
    draft_of(&room, "c.txt", b"", &long);
    draft_of(&room, "b.txt", b"", &long);
    let drafts = room.drafts();
    assert_eq!(drafts.tidy(|file| fs::remove_file(file)), 1);
    let left = drafts.left();
    let left: Vec<_> = left
        .iter()
        .map(|left| left.path.file_name().unwrap())
        .collect();
    assert_eq!(left, ["b.txt", "c.txt"]);
}

#[test]
fn the_folder_of_drafts_is_closed_to_others_and_to_the_backup() {
    let room = Room::new();
    draft_of(&room, "total.txt", b"one\n", "mine\n");
    let folder = room.data().join("drafts");
    assert_eq!(fs::metadata(&folder).unwrap().mode() & 0o777, 0o700);
    for name in names(&folder) {
        let known = fs::metadata(folder.join(name)).unwrap();
        assert_eq!(known.mode() & 0o777, 0o600);
    }
    let told = run("/usr/bin/tmutil", &["isexcluded"], &folder);
    assert!(told.starts_with("[Excluded]"), "{told}");
}

#[test]
fn at_the_start_everything_that_was_left_is_put_in_order() {
    let room = Room::new();
    let path = draft_of(&room, "total.txt", b"one\n", "mine\n");
    let old = draft_of(&room, "old.txt", b"one\n", "forgotten\n");
    make_older(&room, 31);
    draft_of(&room, "total.txt", b"one\n", "mine\n");
    let writing = room.data().join("kept").join("writing");
    fs::create_dir_all(&writing).unwrap();
    fs::write(writing.join("999999-3-private.fresh"), b"KEY=one\n").unwrap();
    let thrown = RefCell::new(0);
    let bin = |file: &Path| {
        *thrown.borrow_mut() += 1;
        fs::remove_file(file)
    };
    let start = at_start(&room.kept(), &room.drafts(), bin);
    assert!(start.torn.is_empty());
    let left: Vec<_> = start.left.iter().map(|left| &left.path).collect();
    assert_eq!((left, *thrown.borrow()), (vec![&path], 1));
    assert!(room.drafts().of(&old).is_none());
    assert!(names(&writing).is_empty(), "a secret was left");
}

#[test]
fn what_another_usta_is_writing_is_not_cleared() {
    let room = Room::new();
    let path = draft_of(&room, "total.txt", b"one\n", "mine\n");
    let folder = room.data().join("drafts");
    fs::write(folder.join("half-written.base"), b"one\n").unwrap();
    let held = fs::File::open(folder.join("lock")).unwrap();
    held.lock().unwrap();
    make_older(&room, 31);
    assert_eq!(room.drafts().tidy(|file| fs::remove_file(file)), 0);
    fs::write(&path, b"mine\n").unwrap();
    assert!(room.drafts().left().is_empty(), "it is on the disk already");
    assert_eq!(files(&room).len(), 3);
    drop(held);
    room.drafts().tidy(|file| fs::remove_file(file));
    assert!(files(&room).is_empty());
}
