use std::fs;
use std::os::unix::fs::{MetadataExt as _, symlink};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use ade_files::{Access, Encoding, Ends, Found, Refused, Why, open};

use crate::support::{Look, Room, opened, put, run, set_mode};

const SCRIPT: &str = "#!/bin/sh\necho x\n";

fn long_ago(path: &Path) {
    let then = SystemTime::now() - Duration::from_secs(86_400);
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(then).unwrap();
}

fn with_the_letter(bytes: &[u8]) -> Vec<u8> {
    let at = bytes.iter().position(|byte| *byte == b'x').unwrap();
    let mut wanted = bytes.to_vec();
    wanted[at] = b'y';
    wanted
}

fn changes_one_letter(room: &Room, path: &Path) {
    long_ago(path);
    let (bytes, look, names) = (fs::read(path).unwrap(), Look::at(path), room.names());
    let modified = fs::metadata(path).unwrap().modified().unwrap();
    let before = opened(path);
    assert_eq!(before.access, Access::Free);
    let text = before.text.replacen('x', "y", 1);
    let saved = put(path, &before, &text, &room.kept()).unwrap();
    assert_eq!(
        fs::read(path).unwrap().escape_ascii().to_string(),
        with_the_letter(&bytes).escape_ascii().to_string()
    );
    Look::at(path).is_the_same_as(&look);
    assert_eq!(room.names(), names, "something was left beside the file");
    assert!(fs::metadata(path).unwrap().modified().unwrap() > modified);
    let after = opened(path);
    assert_eq!(*after.text, *text);
    assert_eq!(after.form, before.form);
    assert!(after.stamp.same_text(&saved.stamp));
}

fn keeps(bytes: &[u8]) -> ade_files::Opened {
    let room = Room::new();
    let path = room.file("total.txt", bytes);
    let before = opened(&path);
    changes_one_letter(&room, &path);
    before
}

#[test]
fn line_feeds() {
    assert_eq!(keeps(b"one\nx\nthree\n").form.ends, Ends::Lf);
}

#[test]
fn carriage_returns_with_line_feeds() {
    let before = keeps(b"one\r\nx\r\nthree\r\n");
    assert_eq!(before.form.ends, Ends::Crlf);
    assert_eq!(&*before.text, "one\nx\nthree\n");
}

#[test]
fn mixed_ends() {
    let before = keeps(b"one\r\ntwo\nx\r\nfour\nfive\r\n");
    assert_eq!(before.form.ends, Ends::Mixed);
    assert_eq!(&*before.text, "one\ntwo\nx\nfour\nfive\n");
}

#[test]
fn a_lone_carriage_return() {
    let before = keeps(b"one\rtwo x\nthree\r\r\n");
    assert_eq!(&*before.text, "one\rtwo x\nthree\r\n");
}

#[test]
fn no_line_end_at_the_end() {
    keeps(b"one\nx");
}

#[test]
fn three_empty_lines_at_the_end() {
    keeps(b"x\n\n\n\n");
}

#[test]
fn an_empty_file() {
    let room = Room::new();
    let path = room.file("empty.txt", b"");
    let before = opened(&path);
    assert_eq!(&*before.text, "");
    put(&path, &before, "x", &room.kept()).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"x");
}

#[test]
fn one_line_end_alone() {
    let room = Room::new();
    for (alone, wanted) in [("\n", "x\n"), ("\r\n", "x\r\n")] {
        let path = room.file("alone.txt", alone);
        let before = opened(&path);
        assert_eq!(&*before.text, "\n");
        put(&path, &before, "x\n", &room.kept()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), wanted);
    }
}

#[test]
fn a_mark_at_the_start() {
    let before = keeps(b"\xEF\xBB\xBFone\nx\n");
    assert!(before.form.bom);
    assert_eq!(&*before.text, "one\nx\n");
}

#[test]
fn a_mark_at_the_start_with_carriage_returns() {
    keeps(b"\xEF\xBB\xBFone\r\nx\r\n");
}

#[test]
fn tabs_and_spaces_at_the_ends_of_lines() {
    keeps(b"\tone  \t\n  \nx \t \n\t");
}

#[test]
fn pictures_and_letters_of_several_signs() {
    keeps("👩‍👩‍👧‍👦 x 🇰🇿 e\u{301} й и\u{306} қазақ\n".as_bytes());
}

#[test]
fn a_line_separator_is_no_line_end() {
    let before = keeps("one\u{2028}two\u{85}three\u{b}\u{c} x\n".as_bytes());
    assert_eq!(before.form.ends, Ends::Lf);
}

#[test]
fn rights() {
    let room = Room::new();
    for mode in [0o600, 0o640, 0o644, 0o755, 0o751] {
        let path = room.file("run.sh", SCRIPT);
        set_mode(&path, mode);
        changes_one_letter(&room, &path);
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, mode);
    }
}

#[test]
fn notes_of_the_system() {
    let room = Room::new();
    let path = room.file("from the web.sh", SCRIPT);
    let quarantine = ["-w", "com.apple.quarantine", "0083;5f1b0000;Safari;"];
    run("/usr/bin/xattr", &quarantine, &path);
    run("/usr/bin/xattr", &["-w", "user.note", "привет"], &path);
    run("/usr/bin/chflags", &["hidden"], &path);
    run("/bin/chmod", &["+a", "everyone allow read"], &path);
    set_mode(&path, 0o751);
    println!("{}", run("/bin/ls", &["-lideO@"], &path));
    changes_one_letter(&room, &path);
    println!("{}", run("/bin/ls", &["-lideO@"], &path));
}

#[test]
fn a_group_that_is_not_the_one_of_the_folder() {
    let room = Room::new();
    let path = room.file("shared.txt", b"x\n");
    let everyone = 12;
    std::os::unix::fs::chown(&path, None, Some(everyone)).unwrap();
    changes_one_letter(&room, &path);
    assert_eq!(fs::metadata(&path).unwrap().gid(), everyone);
}

#[test]
fn a_second_fork_of_an_old_mac_file() {
    let room = Room::new();
    let path = room.file("old.txt", b"x\n");
    let fork = path.join("..namedfork").join("rsrc");
    fs::write(&fork, vec![7; 300_000]).unwrap();
    let began = Instant::now();
    while !run("/usr/bin/xattr", &[], &path).contains("ResourceFork") {
        assert!(began.elapsed().as_secs() < 60, "macOS never listed it");
    }
    changes_one_letter(&room, &path);
    assert_eq!(fs::read(&fork).unwrap(), vec![7; 300_000]);
}

#[test]
fn a_rule_that_allows() {
    let room = Room::new();
    let path = room.file("shared.txt", b"x\n");
    run("/bin/chmod", &["+a", "everyone allow read,write"], &path);
    changes_one_letter(&room, &path);
}

#[test]
fn a_rule_that_forbids_to_delete() {
    let room = Room::new();
    let path = room.file("pinned.txt", b"x\n");
    run("/bin/chmod", &["+a", "everyone deny delete"], &path);
    let inode = fs::metadata(&path).unwrap().ino();
    changes_one_letter(&room, &path);
    assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
    run("/bin/chmod", &["-N"], &path);
}

#[test]
fn a_file_with_two_names() {
    let room = Room::new();
    let path = room.file("one.txt", b"x\n");
    let twin = room.elsewhere().join("two.txt");
    fs::hard_link(&path, &twin).unwrap();
    changes_one_letter(&room, &path);
    assert_eq!(fs::read(&twin).unwrap(), b"y\n");
}

#[test]
fn a_link_beside_the_file() {
    let room = Room::new();
    let path = room.file("real.txt", b"x\n");
    let link = room.project().join("link.txt");
    symlink("real.txt", &link).unwrap();
    assert_eq!(
        opened(&link).leads_to,
        Some(fs::canonicalize(&path).unwrap())
    );
    assert_eq!(opened(&path).leads_to, None);
    changes_one_letter(&room, &link);
    assert_eq!(fs::read_link(&link).unwrap(), Path::new("real.txt"));
    assert_eq!(fs::read(&path).unwrap(), b"y\n");
}

#[test]
fn a_link_out_of_the_project() {
    let room = Room::new();
    let outside = room.elsewhere().join("notes.txt");
    fs::write(&outside, b"x\n").unwrap();
    let link = room.project().join("notes.txt");
    symlink(&outside, &link).unwrap();
    changes_one_letter(&room, &link);
    assert_eq!(fs::read_link(&link).unwrap(), outside);
    assert_eq!(fs::read(&outside).unwrap(), b"y\n");
    assert_eq!(crate::support::names(&room.elsewhere()), ["notes.txt"]);
}

#[test]
fn a_link_to_nowhere() {
    let room = Room::new();
    let link = room.project().join("lost.txt");
    symlink("nowhere.txt", &link).unwrap();
    assert!(matches!(open(&link).unwrap(), Found::Missing));
    assert_eq!(room.names(), ["lost.txt"]);
}

#[test]
fn a_name_with_spaces_and_cyrillic_in_both_spellings() {
    let room = Room::new();
    for name in [
        "счёт за май 🎉.txt",
        "сче\u{308}т за июнь.txt",
        "ТЕТРАДЬ.txt",
    ] {
        let path = room.file(name, "x — ёж\n");
        changes_one_letter(&room, &path);
        assert!(room.names().iter().any(|found| found == name), "{name}");
    }
    let other_spelling = room.project().join("сче\u{308}т за май 🎉.txt");
    let names = room.names();
    let before = opened(&other_spelling);
    put(&other_spelling, &before, "z\n", &room.kept()).unwrap();
    assert_eq!(room.names(), names);
}

#[test]
fn a_file_that_may_not_be_written() {
    let room = Room::new();
    let path = room.file("read only.txt", b"x\n");
    set_mode(&path, 0o444);
    let before = opened(&path);
    assert_eq!(before.access, Access::OnlyRead(Why::NoPermission));
    let refused = put(&path, &before, "y\n", &room.kept()).unwrap_err();
    assert!(matches!(refused, Refused::OnlyRead(Why::NoPermission)));
    assert_eq!(fs::read(&path).unwrap(), b"x\n");
}

#[test]
fn a_locked_file() {
    let room = Room::new();
    for flag in ["uchg", "uappnd"] {
        let path = room.file(flag, b"x\n");
        run("/usr/bin/chflags", &[flag], &path);
        let before = opened(&path);
        let refused = put(&path, &before, "y\n", &room.kept());
        run("/usr/bin/chflags", &["0"], &path);
        assert_eq!(before.access, Access::OnlyRead(Why::Locked));
        assert!(matches!(refused, Err(Refused::OnlyRead(Why::Locked))));
        assert_eq!(fs::read(&path).unwrap(), b"x\n");
    }
}

#[test]
fn a_folder_that_may_not_be_written() {
    let room = Room::new();
    let path = room.file("inside.txt", b"x\r\nlonger than before\r\n");
    set_mode(&room.project(), 0o555);
    changes_one_letter(&room, &path);
    let before = opened(&path);
    put(&path, &before, "short\n", &room.kept()).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"short\r\n");
    set_mode(&room.project(), 0o755);
}

#[test]
fn another_encoding_is_shown_and_never_written() {
    let room = Room::new();
    let bytes = b"\xCF\xF0\xE8\xE2\xE5\xF2, \xEC\xE8\xF0! \xDD\xF2\xEE \xF1\xF7\xB8\xF2.\r\n";
    let path = room.file("old.txt", bytes);
    let before = opened(&path);
    assert_eq!(&*before.text, "Привет, мир! Это счёт.\n");
    assert_eq!(before.form.encoding, Encoding::Other("windows-1251"));
    let why = Why::NotUtf8("windows-1251");
    assert_eq!(before.access, Access::OnlyRead(why));
    let refused = put(&path, &before, "Пока\n", &room.kept()).unwrap_err();
    assert!(matches!(refused, Refused::OnlyRead(told) if told == why));
    assert_eq!(fs::read(&path).unwrap(), bytes);
}

#[test]
fn saved_without_an_edit_it_is_not_touched() {
    let room = Room::new();
    let path = room.file("same.txt", b"\xEF\xBB\xBFone\r\ntwo\nthree");
    long_ago(&path);
    let known = fs::metadata(&path).unwrap();
    let before = opened(&path);
    put(&path, &before, &before.text, &room.kept()).unwrap();
    let after = fs::metadata(&path).unwrap();
    assert_eq!(
        (after.ino(), after.mtime_nsec(), after.ctime_nsec()),
        (known.ino(), known.mtime_nsec(), known.ctime_nsec())
    );
}
