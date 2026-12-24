use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ade_files::{Kept, Save, save};

use crate::support::{Room, is_secret, opened};

const PLACE: &str = "USTA_TEST_SAVES_HERE";
const IN_PLACE: &str = "USTA_TEST_SAVES_IN_PLACE";
const HANGS: Duration = Duration::from_secs(120);
const NOBODY: &str = "999999-0.json";

fn long(letter: char) -> String {
    let lines = if letter == 'a' { 9_000 } else { 14_000 };
    format!("{}\n", letter.to_string().repeat(79)).repeat(lines)
}

fn is_whole(bytes: &[u8]) -> bool {
    [long('a'), long('b')]
        .iter()
        .any(|text| text.as_bytes() == bytes)
}

#[test]
fn the_writer_that_is_killed() {
    let Some(room) = env::var_os(PLACE).map(PathBuf::from) else {
        return;
    };
    let path = room.join("project").join("total.txt");
    let kept = Kept::new(room.join("data").join("kept"), is_secret);
    loop {
        for letter in ['b', 'a'] {
            let before = opened(&path);
            let ask = Save {
                path: &path,
                text: &long(letter),
                form: &before.form,
                over: &before.stamp,
                in_place: env::var_os(IN_PLACE).is_some(),
            };
            save(&ask, &kept).unwrap();
        }
    }
}

fn writer(room: &Room, in_place: bool) -> Child {
    let mut command = Command::new(env::current_exe().unwrap());
    command
        .args(["--exact", "killed_while_saving::the_writer_that_is_killed"])
        .env(PLACE, room.project().parent().unwrap())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if in_place {
        command.env(IN_PLACE, "1");
    }
    command.spawn().unwrap()
}

fn desk(room: &Room) -> Vec<String> {
    let writing = room.data().join("kept").join("writing");
    let inside = fs::read_dir(writing).into_iter().flatten().flatten();
    let names = inside.map(|entry| entry.file_name().into_string().unwrap());
    names.collect()
}

fn entry(room: &Room) -> Option<Vec<u8>> {
    let writing = room.data().join("kept").join("writing");
    let name = desk(room)
        .into_iter()
        .find(|name| name.ends_with(".json"))?;
    let told = fs::read(writing.join(name)).ok()?;
    told.ends_with(b"}").then_some(told)
}

fn killed_after(room: &Room, in_place: bool, round: u64) {
    let mut child = writer(room, in_place);
    let began = Instant::now();
    while desk(room).is_empty() {
        assert!(began.elapsed() < HANGS, "the writer never wrote");
        assert!(child.try_wait().unwrap().is_none(), "the writer ended");
    }
    thread::sleep(Duration::from_micros(round * 1_733 % 40_000));
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn the_file_is_whole_and_nothing_is_left_beside_it() {
    let room = Room::new();
    let path = room.file("total.txt", long('a'));
    let mut left = BTreeMap::new();
    for round in 0..60 {
        killed_after(&room, false, round);
        assert!(is_whole(&fs::read(&path).unwrap()), "round {round}");
        assert_eq!(room.names(), ["total.txt"], "seen in the project");
        let was_left = desk(&room).iter().any(|name| name.ends_with(".fresh"));
        let kept = room.kept();
        assert!(kept.after_a_crash().is_empty());
        assert!(desk(&room).is_empty());
        let state = match (was_left, &kept.versions(&path)[..]) {
            (false, _) => "between two saves",
            (_, [newest, ..]) if format!("{newest:?}").contains("Aside") => "before the exchange",
            _ => "after the exchange",
        };
        *left.entry(state).or_insert(0) += 1;
    }
    println!("killed 60 times: {left:?}");
    assert!(left.keys().any(|state| *state != "between two saves"));
}

#[test]
fn written_in_place_it_is_whole_or_its_copy_is_offered() {
    let room = Room::new();
    let path = room.file("total.txt", long('a'));
    let mut offered = 0;
    for round in 0..60 {
        killed_after(&room, true, round);
        let kept = room.kept();
        for torn in kept.after_a_crash() {
            offered += 1;
            kept.put_back(&torn).unwrap();
        }
        assert!(is_whole(&fs::read(&path).unwrap()), "round {round}");
        assert!(desk(&room).is_empty());
    }
    println!("killed 60 times in place, the copy was offered {offered} times");
}

fn entry_of_a_save(room: &Room, path: &Path, in_place: bool) -> Vec<u8> {
    let before = opened(path);
    let (text, kept) = (long('b'), room.kept());
    let ask = Save {
        path,
        text: &text,
        form: &before.form,
        over: &before.stamp,
        in_place,
    };
    thread::scope(|scope| {
        let saving = scope.spawn(|| save(&ask, &kept).unwrap());
        let mut seen = None;
        while seen.is_none() {
            assert!(!saving.is_finished(), "the entry was never there");
            seen = entry(room);
        }
        seen.unwrap()
    })
}

#[test]
fn a_file_written_by_half_is_told_and_its_copy_goes_back() {
    let room = Room::new();
    let path = room.file("total.txt", long('a'));
    let entry = entry_of_a_save(&room, &path, true);
    let writing = room.data().join("kept").join("writing");
    let kept = room.kept();

    fs::write(writing.join(NOBODY), &entry).unwrap();
    assert!(kept.after_a_crash().is_empty(), "it was written to the end");
    assert!(desk(&room).is_empty());

    let half = [&long('b')[..40_000], &long('a')[40_000..]].concat();
    fs::write(&path, &half).unwrap();
    fs::write(writing.join(NOBODY), &entry).unwrap();
    let torn = kept.after_a_crash();
    assert_eq!(torn.len(), 1);
    assert_eq!(
        kept.after_a_crash().len(),
        1,
        "it is told until it is answered"
    );
    kept.tidy();
    kept.put_back(&torn[0]).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), long('a'));
    assert!(kept.after_a_crash().is_empty());
    let newest = kept.versions(&path).remove(0).open().unwrap();
    assert!(matches!(newest, ade_files::Found::Text(found) if *found.text == *half));
}

#[test]
fn what_was_left_beside_a_file_on_another_disk_is_gathered() {
    let room = Room::new();
    let path = room.file("total.txt", long('a'));
    let told = String::from_utf8(entry_of_a_save(&room, &path, false)).unwrap();
    let writing = room.data().join("kept").join("writing");
    let mut told: serde_json::Value = serde_json::from_str(&told).unwrap();
    let kept = room.kept();
    let known = kept.versions(&path).len();
    for (name, is_gathered) in [(".total.txt.usta-1a2b3c4d", true), ("notes.txt", false)] {
        let beside = room.file(name, long('a'));
        told["fresh"] = beside.to_str().into();
        fs::write(writing.join(NOBODY), told.to_string()).unwrap();
        assert!(kept.after_a_crash().is_empty());
        assert_eq!(beside.exists(), !is_gathered, "{name}");
        assert!(desk(&room).is_empty());
    }
    assert_eq!(kept.versions(&path).len(), known + 1);
}

#[test]
fn what_was_left_of_a_private_file_is_thrown_away() {
    let room = Room::new();
    let path = room.file("total.txt", long('a'));
    let told = String::from_utf8(entry_of_a_save(&room, &path, false)).unwrap();
    let writing = room.data().join("kept").join("writing");
    let private = room.file(".env", b"KEY=one\n");
    let left = writing.join("999999-0.fresh");
    fs::write(&left, b"KEY=two\n").unwrap();
    let mut told: serde_json::Value = serde_json::from_str(&told).unwrap();
    told["path"] = fs::canonicalize(&private).unwrap().to_str().into();
    told["fresh"] = left.to_str().into();
    fs::write(writing.join(NOBODY), told.to_string()).unwrap();
    let kept = room.kept();
    assert!(kept.after_a_crash().is_empty());
    assert!(desk(&room).is_empty());
    assert!(kept.versions(&private).is_empty());
}
