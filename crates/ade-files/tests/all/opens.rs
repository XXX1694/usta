use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::time::SystemTime;

use ade_files::{Access, Encoding, FileError, Found, Why, open, open_after};

use crate::support::{Room, opened, run, set_mode};

fn found(name: &str, bytes: &[u8]) -> Found {
    let room = Room::new();
    open(&room.file(name, bytes)).unwrap()
}

#[test]
fn what_is_no_text_is_told_apart() {
    let room = Room::new();
    let pipe = room.project().join("pipe");
    run("/usr/bin/mkfifo", &[], &pipe);
    assert!(matches!(open(&pipe).unwrap(), Found::Special));
    assert!(matches!(
        open(Path::new("/dev/null")).unwrap(),
        Found::Special
    ));
    assert!(matches!(open(&room.project()).unwrap(), Found::Folder));
    let nowhere = room.project().join("no such folder").join("a.txt");
    assert!(matches!(open(&nowhere).unwrap(), Found::Missing));
    let below_a_file = room.file("a.txt", b"a").join("b.txt");
    assert!(matches!(open(&below_a_file).unwrap(), Found::Missing));
}

#[test]
fn a_picture_is_known_by_what_is_in_it() {
    for bytes in [
        &b"\x89PNG\r\n\x1A\n\0\0"[..],
        b"\xFF\xD8\xFF\xE0\0",
        b"GIF89a\0",
        b"RIFF\x10\0\0\0WEBPVP8 ",
        b"BM\x36\0\0\0",
    ] {
        assert!(matches!(found("picture.txt", bytes), Found::Picture(_)));
    }
    for text in ["BMW is a car\n", "GIF is a word\n", "RIFF, a file\n"] {
        assert!(matches!(found("a.png", text.as_bytes()), Found::Text(_)));
    }
}

#[test]
fn a_zero_near_the_start_is_no_text() {
    assert!(matches!(
        found("a.out", b"\xCF\xFA\xED\xFE\0\0"),
        Found::Binary(6)
    ));
    let mut late = vec![b'a'; 9_000];
    late.push(0);
    assert!(matches!(found("late.txt", &late), Found::Text(_)));
}

#[test]
fn a_file_above_the_limit_is_not_read() {
    let room = Room::new();
    let path = room.file("log.txt", b"");
    let megabytes = 51 * 1024 * 1024;
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(megabytes)
        .unwrap();
    assert!(matches!(open(&path).unwrap(), Found::TooLarge(size) if size == megabytes));
}

#[test]
fn wide_letters_are_shown_and_only_read() {
    let little = b"\xFF\xFE\x1F\x04\x40\x04\x38\x04\r\0\n\0";
    let big = b"\xFE\xFF\x04\x1F\x04\x40\x04\x38\0\r\0\n";
    for (bytes, name) in [(&little[..], "UTF-16LE"), (big, "UTF-16BE")] {
        let Found::Text(shown) = found("wide.txt", bytes) else {
            panic!("{name} is text");
        };
        assert_eq!(&*shown.text, "При\n");
        assert_eq!(shown.form.encoding, Encoding::Other(name));
        assert_eq!(shown.access, Access::OnlyRead(Why::NotUtf8(name)));
    }
}

#[test]
fn an_old_encoding_is_guessed() {
    for (bytes, name, text) in [
        (
            &b"caf\xE9 cr\xE8me, d\xE9j\xE0 vu, tr\xE8s bien\n"[..],
            "windows-1252",
            "café crème, déjà vu, très bien\n",
        ),
        (
            b"\xF0\xD2\xC9\xD7\xC5\xD4, \xCB\xC1\xCB \xC4\xC5\xCC\xC1? \xE8\xCF\xD2\xCF\xDB\xCF\n",
            "KOI8-U",
            "Привет, как дела? Хорошо\n",
        ),
    ] {
        let Found::Text(shown) = found("old.txt", bytes) else {
            panic!("{name} is text");
        };
        assert_eq!(
            (&*shown.text, shown.form.encoding),
            (text, Encoding::Other(name))
        );
    }
}

#[test]
fn a_file_that_may_not_be_read_says_so() {
    let room = Room::new();
    let path = room.file("closed.txt", b"a\n");
    set_mode(&path, 0);
    assert!(matches!(open(&path), Err(FileError::NoPermission)));
}

#[test]
fn a_touched_file_is_no_news_and_a_changed_one_is() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let known = opened(&path).stamp;
    assert!(open_after(&path, &known).unwrap().is_none());
    let file = fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(SystemTime::now()).unwrap();
    assert!(open_after(&path, &known).unwrap().is_none());
    let twin = room.file("twin.txt", b"one\n");
    fs::rename(&twin, &path).unwrap();
    assert!(open_after(&path, &known).unwrap().is_none());

    let before = fs::metadata(&path).unwrap();
    let known = opened(&path).stamp;
    fs::write(&path, b"two\n").unwrap();
    file_with_the_time_of(&path, &before);
    assert_eq!(
        fs::metadata(&path).unwrap().mtime_nsec(),
        before.mtime_nsec()
    );
    assert!(matches!(
        open_after(&path, &known).unwrap(),
        Some(Found::Text(_))
    ));

    fs::remove_file(&path).unwrap();
    assert!(matches!(
        open_after(&path, &known).unwrap(),
        Some(Found::Missing)
    ));
}

fn file_with_the_time_of(path: &Path, known: &fs::Metadata) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(known.modified().unwrap()).unwrap();
}
