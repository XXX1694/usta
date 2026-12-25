use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use ade_files::{Planned, put_back, write_all};

use crate::support::{Room, opened, set_mode};

fn planned(path: &Path, from: &str, to: &str) -> Planned {
    let was = opened(path);
    Planned {
        path: path.to_owned(),
        text: was.text.replace(from, to).into(),
        was,
    }
}

fn texts(paths: &[PathBuf]) -> Vec<String> {
    let read = paths.iter().map(|path| fs::read_to_string(path).unwrap());
    read.collect()
}

fn three(room: &Room) -> [PathBuf; 3] {
    ["one.txt", "two.txt", "three.txt"].map(|name| room.file(name, format!("{name} old\r\n")))
}

#[test]
fn many_files_are_written_and_put_back_as_one() {
    let room = Room::new();
    let files = three(&room);
    let before = texts(&files);
    let all = files.iter().map(|path| planned(path, "old", "new"));
    let many = write_all(all.collect(), &room.kept());
    assert!(many.left.is_empty() && many.stopped.is_none());
    let after = ["one.txt new\r\n", "two.txt new\r\n", "three.txt new\r\n"];
    assert_eq!(texts(&files), after);
    let back = put_back(many.written, &room.kept());
    assert!(back.left.is_empty() && back.stuck.is_empty());
    assert_eq!(texts(&files), before);
}

#[test]
fn a_file_that_changed_meanwhile_is_left_as_it_is() {
    let room = Room::new();
    let files = three(&room);
    let all: Vec<_> = files
        .iter()
        .map(|path| planned(path, "old", "new"))
        .collect();
    fs::write(&files[1], "theirs").unwrap();
    let many = write_all(all, &room.kept());
    assert_eq!(many.left, [files[1].clone()]);
    assert_eq!(texts(&files)[1], "theirs");
    fs::write(&files[2], "later").unwrap();
    let not_put = put_back(many.written, &room.kept());
    assert_eq!(not_put.left, [files[2].clone()], "nobody's work is undone");
    let now = texts(&files);
    assert_eq!(now, ["one.txt old\r\n", "theirs", "later"]);
}

#[test]
fn a_file_that_can_only_be_read_is_named_and_the_others_are_written() {
    let room = Room::new();
    let files = three(&room);
    let all: Vec<_> = files
        .iter()
        .map(|path| planned(path, "old", "new"))
        .collect();
    set_mode(&files[0], 0o444);
    let many = write_all(all, &room.kept());
    assert_eq!(many.left, [files[0].clone()]);
    assert_eq!(many.written.len(), 2);
    set_mode(&files[0], 0o644);
}

#[test]
fn what_somebody_wrote_in_the_last_moment_wins() {
    let room = Room::new();
    let path = room.file("one.txt", "old\n");
    let mut theirs = fs::OpenOptions::new().append(true).open(&path).unwrap();
    let mut many = write_all(vec![planned(&path, "old", "new")], &room.kept());
    assert_eq!(fs::read_to_string(&path).unwrap(), "new\n");
    theirs.write_all(b"theirs\n").unwrap();
    theirs.sync_all().unwrap();
    let given = many.gives_way_to_the_late(&room.kept());
    assert_eq!(given, std::slice::from_ref(&path));
    assert!(many.written.is_empty());
    assert_eq!(fs::read_to_string(&path).unwrap(), "old\ntheirs\n");
}
