use std::fs;
use std::io::Write as _;
use std::os::unix::fs::{MetadataExt as _, symlink};
use std::path::Path;

use ade_files::{Basis, Ends, Form, Found, Kept, Meeting, Refused, Save, Taken, plain, save};

use crate::support::{Look, Room, make, opened, put, run, set_mode};

#[test]
fn what_somebody_wrote_meanwhile_is_not_written_over() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let before = opened(&path);
    fs::write(&path, b"theirs\r\n").unwrap();
    let refused = put(&path, &before, "mine\n", &room.kept()).unwrap_err();
    let Refused::Changed(now) = refused else {
        panic!("{refused:?}");
    };
    assert!(matches!(*now, Found::Text(now) if &*now.text == "theirs\n"));
    assert_eq!(fs::read(&path).unwrap(), b"theirs\r\n");
    fs::write(&path, b"\0\0\0").unwrap();
    let refused = put(&path, &before, "mine\n", &room.kept()).unwrap_err();
    assert!(matches!(refused, Refused::Changed(now) if matches!(*now, Found::Binary(3))));
    assert_eq!(room.names(), ["total.txt"]);
}

#[test]
fn a_file_that_is_gone_is_not_made_again_by_saving() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let before = opened(&path);
    fs::remove_file(&path).unwrap();
    let refused = put(&path, &before, "mine\n", &room.kept());
    assert!(matches!(refused, Err(Refused::Gone)));
    assert!(room.names().is_empty());
}

#[test]
fn a_gone_file_is_made_again_when_asked_with_its_rights_and_its_folder() {
    let room = Room::new();
    let folder = room.project().join("bin");
    fs::create_dir(&folder).unwrap();
    let path = folder.join("run.sh");
    fs::write(&path, b"\xEF\xBB\xBFone\r\n").unwrap();
    set_mode(&path, 0o755);
    let before = opened(&path);
    fs::remove_dir_all(&folder).unwrap();
    let stamp = make(&path, "two\n", Some(&before), &room.kept()).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFtwo\r\n");
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o755);
    assert!(opened(&path).stamp.same_text(&stamp));
}

#[test]
fn a_new_file_has_the_rights_new_files_have_here() {
    let room = Room::new();
    let usual = fs::metadata(room.file("usual.txt", b"")).unwrap().mode();
    let path = room.project().join("new.txt");
    let no_folder = room.elsewhere().join("a file");
    fs::write(&no_folder, b"").unwrap();
    for kept in [room.kept(), Kept::new(no_folder, |_| false)] {
        make(&path, "one\n", None, &kept).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().mode(), usual);
        assert_eq!(fs::read(&path).unwrap(), b"one\n");
        assert_eq!(room.names(), ["new.txt", "usual.txt"]);
        fs::remove_file(&path).unwrap();
    }
}

#[test]
fn a_new_file_never_takes_the_place_of_another() {
    let room = Room::new();
    let path = room.file("total.txt", b"theirs\n");
    let refused = make(&path, "mine\n", None, &room.kept()).unwrap_err();
    assert!(matches!(refused, Refused::Changed(now) if matches!(&*now, Found::Text(_))));
    assert_eq!(fs::read(&path).unwrap(), b"theirs\n");
    assert_eq!(room.names(), ["total.txt"]);
}

#[test]
fn through_a_link_to_nowhere_the_file_is_made_where_the_link_leads() {
    let room = Room::new();
    let link = room.project().join("lost.txt");
    symlink("deep/real.txt", &link).unwrap();
    make(&link, "here\n", None, &room.kept()).unwrap();
    assert_eq!(fs::read_link(&link).unwrap(), Path::new("deep/real.txt"));
    let real = room.project().join("deep").join("real.txt");
    assert_eq!(fs::read(&real).unwrap(), b"here\n");
    symlink("round.txt", room.project().join("round.txt")).unwrap();
    let round = room.project().join("round.txt");
    let refused = make(&round, "x", None, &room.kept());
    assert!(matches!(refused, Err(Refused::Failed(_))));
}

#[test]
fn a_usual_file_is_exchanged_whole() {
    let room = Room::new();
    let path = room.file("total.txt", b"one\n");
    let reader = fs::File::open(&path).unwrap();
    let inode = fs::metadata(&path).unwrap().ino();
    put(&path, &opened(&path), "two\n", &room.kept()).unwrap();
    assert_ne!(fs::metadata(&path).unwrap().ino(), inode);
    assert_eq!(std::io::read_to_string(reader).unwrap(), "one\n");
}

#[test]
fn in_place_when_the_project_asks_for_it() {
    let room = Room::new();
    let path = room.file("mounted.conf", b"one\ntwo\nthree\n");
    let inode = fs::metadata(&path).unwrap().ino();
    let mut before = opened(&path);
    for text in ["one\n", "one\nand many more\nlines than before\n", ""] {
        let ask = Save {
            path: &path,
            text,
            form: &before.form,
            over: &before.stamp,
            in_place: true,
        };
        before.stamp = save(&ask, &room.kept()).unwrap().stamp;
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        assert_eq!(fs::metadata(&path).unwrap().ino(), inode);
    }
}

#[test]
fn the_rights_somebody_gave_meanwhile_stay() {
    let room = Room::new();
    let path = room.file("run.sh", b"one\n");
    let before = opened(&path);
    set_mode(&path, 0o755);
    put(&path, &before, "two\n", &room.kept()).unwrap();
    assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o755);
}

#[test]
fn a_file_the_system_has_packed_stays_readable() {
    let room = Room::new();
    let loose = room.elsewhere().join("packed.txt");
    fs::write(&loose, "the same line again\n".repeat(4_000)).unwrap();
    let path = room.project().join("packed.txt");
    let from = loose.to_str().unwrap();
    run("/usr/bin/ditto", &["--hfsCompression", from], &path);
    let packed = 0x20;
    let flags = |path: &Path| {
        use std::os::macos::fs::MetadataExt as _;
        fs::metadata(path).unwrap().st_flags()
    };
    assert_eq!(flags(&path) & packed, packed);
    let before = opened(&path);
    let text = before.text.replacen("same", "other", 1);
    put(&path, &before, &text, &room.kept()).unwrap();
    assert_eq!(flags(&path) & packed, 0);
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
}

#[test]
fn in_a_folder_that_lets_nobody_delete_nothing_is_left_behind() {
    let room = Room::new();
    let path = room.file("a.txt", b"one\n");
    let rule = "everyone deny delete_child";
    run("/bin/chmod", &["+a", rule], &room.project());
    let look = Look::at(&path);
    let before = opened(&path);
    let saved = put(&path, &before, "two\n", &room.kept());
    let names = room.names();
    run("/bin/chmod", &["-N"], &room.project());
    saved.unwrap();
    assert_eq!(names, ["a.txt"]);
    assert_eq!(Look::at(&path), look);
    assert_eq!(fs::read(&path).unwrap(), b"two\n");
}

#[test]
fn a_pasted_line_end_of_windows_does_not_spoil_the_file() {
    let room = Room::new();
    for (bytes, pasted, wanted) in [
        ("a\r\nb\r\n", "a\r\nb\nc\n", "a\r\nb\r\nc\r\n"),
        ("a\nb\n", "a\nx\r\ny\r\nb\n", "a\nx\ny\nb\n"),
        ("a\r\nb\n", "a\nx\r\nb\n", "a\r\nx\r\nb\n"),
        ("a\r\r\nb\r\n", "a\r\nB\n", "a\r\r\nB\r\n"),
    ] {
        let path = room.file("total.txt", bytes);
        put(&path, &opened(&path), pasted, &room.kept()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), wanted, "{bytes:?}");
    }
    let path = room.project().join("new.txt");
    make(&path, "a\r\nb\n", None, &room.kept()).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"a\nb\n");
}

#[test]
fn a_pasted_line_end_of_windows_becomes_a_plain_one() {
    assert_eq!(plain("a\r\nb\rc\n"), "a\nb\rc\n");
    assert_eq!(Form::default().ends, Ends::Lf);
}

#[test]
fn what_a_late_writer_adds_is_found_a_moment_later_and_meets_the_text() {
    for name in ["total.txt", ".env"] {
        let room = Room::new();
        let path = room.file(name, b"one\ntwo\nthree\n");
        let mut late = fs::File::options().append(true).open(&path).unwrap();
        let before = Basis::found(&opened(&path));
        let mine = "mine\ntwo\nthree\n";
        let saved = put(&path, &opened(&path), mine, &room.kept()).unwrap();
        let basis = before.saved(mine.into(), saved.stamp);
        let taken = saved.taken.expect("the file was exchanged");
        assert!(taken.late().unwrap().is_none());
        late.write_all(b"theirs\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), mine);
        let found = taken.late().unwrap().expect("somebody wrote into it");
        assert_eq!(&*found.text, "one\ntwo\nthree\ntheirs\n");
        let Some(Meeting::Both(spans)) = basis.meets_late(mine, &found) else {
            panic!("{name}: they do not meet");
        };
        assert_eq!(spans.apply(mine).unwrap(), "mine\ntwo\nthree\ntheirs\n");
    }
    assert_eq!(Taken::LOOK_AGAIN_AFTER.as_secs(), 1);
}
