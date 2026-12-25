use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use ade_files::{Found, Kept, Version};

use crate::support::{Room, names, opened, put, run};

const MINUTE: u64 = 60_000;
const DAY: u64 = 24 * 60 * MINUTE;

fn texts(versions: &[Version]) -> Vec<String> {
    let text = |version: &Version| match version.open().unwrap() {
        Found::Text(opened) => opened.text.to_string(),
        other => panic!("{other:?}"),
    };
    versions.iter().map(text).collect()
}

fn save_all(path: &Path, kept: &Kept, said: &[&str]) {
    for text in said {
        put(path, &opened(path), text, kept).unwrap();
    }
}

fn folders(room: &Room) -> Vec<PathBuf> {
    let kept = room.data().join("kept");
    let inside = fs::read_dir(&kept).into_iter().flatten().flatten();
    inside
        .map(|entry| entry.path())
        .filter(|path| path.join("path").is_file())
        .collect()
}

fn versions_of(room: &Room) -> Vec<PathBuf> {
    let mut files: Vec<_> = folders(room)
        .iter()
        .flat_map(|folder| fs::read_dir(folder).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().unwrap() != "path")
        .collect();
    files.sort();
    files
}

#[test]
fn the_text_before_a_save_is_kept() {
    let room = Room::new();
    let kept = room.kept();
    let path = room.file("total.txt", b"\xEF\xBB\xBFone\r\n");
    save_all(&path, &kept, &["two\n"]);
    let versions = kept.versions(&path);
    assert_eq!(texts(&versions), ["one\n"]);
    assert_eq!(versions[0].size, 8);
    assert!(versions[0].at.elapsed().unwrap().as_secs() < 60);
    fs::remove_file(&path).unwrap();
    assert_eq!(texts(&kept.versions(&path)), ["one\n"]);
}

#[test]
fn a_version_put_aside_by_choice_is_kept_beside_the_others() {
    let room = Room::new();
    let kept = room.kept();
    let path = room.file("total.txt", b"one\n");
    save_all(&path, &kept, &["two\n"]);
    kept.keep(&path, b"theirs\n").unwrap();
    save_all(&path, &kept, &["three\n", "four\n"]);
    make_all_older(&room, 25);
    save_all(&path, &kept, &["five\n"]);
    let all = texts(&kept.versions(&path));
    assert_eq!(all, ["four\n", "theirs\n", "one\n"]);
}

fn make_all_older(room: &Room, seconds: u64) {
    for version in versions_of(room) {
        make_older(&version, seconds * 1_000);
    }
}

fn make_older(version: &Path, millis: u64) {
    let name = version.file_name().unwrap().to_str().unwrap();
    let (at, rest) = name.split_once('-').unwrap();
    let at = at.parse::<u64>().unwrap() - millis;
    fs::rename(version, version.with_file_name(format!("{at:013}-{rest}"))).unwrap();
}

#[test]
fn of_many_saves_one_a_minute_stays_and_the_youngest_wait_for_a_late_writer() {
    let room = Room::new();
    let kept = room.kept();
    let path = room.file("total.txt", b"0\n");
    for text in ["1\n", "2\n", "3\n"] {
        save_all(&path, &kept, &[text]);
        make_all_older(&room, 25);
    }
    assert_eq!(texts(&kept.versions(&path)), ["2\n", "0\n"]);
    save_all(&path, &kept, &["4\n", "5\n"]);
    assert_eq!(texts(&kept.versions(&path)), ["4\n", "3\n", "0\n"]);
    make_all_older(&room, 25);
    save_all(&path, &kept, &["6\n"]);
    assert_eq!(texts(&kept.versions(&path)), ["5\n", "3\n", "0\n"]);
}

#[test]
fn what_somebody_wrote_into_a_kept_version_later_is_not_thinned_out() {
    let room = Room::new();
    let kept = room.kept();
    let path = room.file("total.txt", b"one\n");
    save_all(&path, &kept, &["two\n"]);
    let mut late = fs::File::options().append(true).open(&path).unwrap();
    save_all(&path, &kept, &["three\n"]);
    std::io::Write::write_all(&mut late, b"late\n").unwrap();
    make_all_older(&room, 25);
    save_all(&path, &kept, &["four\n"]);
    let all = texts(&kept.versions(&path));
    assert_eq!(all, ["three\n", "two\nlate\n", "one\n"]);
}

#[test]
fn old_versions_go_after_a_week_and_their_folder_with_them() {
    let room = Room::new();
    let kept = room.kept();
    let path = room.file("total.txt", b"one\n");
    save_all(&path, &kept, &["two\n"]);
    make_older(&versions_of(&room)[0], 6 * DAY);
    kept.tidy();
    assert_eq!(kept.versions(&path).len(), 1);
    make_older(&versions_of(&room)[0], 8 * DAY);
    kept.tidy();
    assert!(kept.versions(&path).is_empty());
    assert!(folders(&room).is_empty());
}

#[test]
fn above_two_hundred_megabytes_the_oldest_go_first() {
    let room = Room::new();
    let kept = room.kept();
    for (number, name) in ["a.txt", "b.txt", "c.txt"].into_iter().enumerate() {
        let path = room.file(name, name);
        kept.keep(&path, name.as_bytes()).unwrap();
        let newest = versions_of(&room)
            .into_iter()
            .find(|file| fs::read(file).unwrap() == name.as_bytes())
            .unwrap();
        fs::File::options()
            .write(true)
            .open(&newest)
            .unwrap()
            .set_len(90 * 1024 * 1024)
            .unwrap();
        make_older(&newest, (number as u64 + 1) * DAY);
    }
    kept.tidy();
    let left = |name: &str| kept.versions(&room.project().join(name)).len();
    assert_eq!([left("a.txt"), left("b.txt"), left("c.txt")], [1, 1, 0]);
}

#[test]
fn of_a_private_file_nothing_is_kept() {
    let room = Room::new();
    let kept = room.kept();
    let path = room.file(".env", b"KEY=one\n");
    save_all(&path, &kept, &["KEY=two\n"]);
    let twin = room.elsewhere().join("twin");
    fs::hard_link(&path, &twin).unwrap();
    save_all(&path, &kept, &["KEY=three\n"]);
    kept.keep(&path, b"KEY=four\n").unwrap();
    assert_eq!(fs::read(&twin).unwrap(), b"KEY=three\n");
    assert!(kept.versions(&path).is_empty());
    assert!(versions_of(&room).is_empty());
    assert_eq!(room.names(), [".env"]);
}

#[test]
fn a_private_name_that_leads_to_a_plain_one_is_private_too() {
    let room = Room::new();
    let kept = room.kept();
    let shared = room.elsewhere().join("shared.dev");
    fs::write(&shared, b"KEY=one\n").unwrap();
    let path = room.project().join(".env");
    std::os::unix::fs::symlink(&shared, &path).unwrap();
    save_all(&path, &kept, &["KEY=two\n"]);
    fs::hard_link(&shared, room.elsewhere().join("twin")).unwrap();
    save_all(&path, &kept, &["KEY=three\n"]);
    kept.keep(&path, b"KEY=four\n").unwrap();
    assert_eq!(fs::read(&shared).unwrap(), b"KEY=three\n");
    assert!(versions_of(&room).is_empty());
}

#[test]
fn without_a_place_for_versions_a_file_is_saved_all_the_same() {
    let room = Room::new();
    fs::write(room.data(), b"no folder").unwrap();
    let path = room.file("total.txt", b"one\n");
    let inode = fs::metadata(&path).unwrap().ino();
    save_all(&path, &room.kept(), &["two\n"]);
    assert_ne!(fs::metadata(&path).unwrap().ino(), inode);
    assert_eq!(fs::read(&path).unwrap(), b"two\n");
    assert_eq!(room.names(), ["total.txt"]);
}

#[test]
fn a_private_file_is_never_written_beside_itself() {
    let room = Room::new();
    fs::write(room.data(), b"no folder").unwrap();
    let path = room.file(".env", b"KEY=one\n");
    let saved = put(&path, &opened(&path), "KEY=two\n", &room.kept());
    assert!(saved.is_err(), "it was made ready beside the file");
    assert_eq!(fs::read(&path).unwrap(), b"KEY=one\n");
    let new = room.project().join("new").join(".env");
    crate::support::make(&new, "KEY=new\n", None, &room.kept()).unwrap();
    assert_eq!(fs::read(&new).unwrap(), b"KEY=new\n");
}

#[test]
fn the_folder_is_closed_to_others_and_to_the_backup() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    save_all(&path, &room.kept(), &["two\n"]);
    let kept = room.data().join("kept");
    assert_eq!(fs::metadata(&kept).unwrap().mode() & 0o777, 0o700);
    for version in versions_of(&room) {
        assert_eq!(fs::metadata(&version).unwrap().mode() & 0o777, 0o600);
    }
    assert!(names(&kept.join("writing")).is_empty());
    let told = run("/usr/bin/tmutil", &["isexcluded"], &kept);
    assert!(told.starts_with("[Excluded]"), "{told}");
}
