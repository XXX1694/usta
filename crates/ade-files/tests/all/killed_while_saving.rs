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
const FILES: [&str; 2] = ["total.txt", ".env"];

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
    let names = FILES.map(|name| room.join("project").join(name));
    let path = names.into_iter().find(|path| path.exists()).unwrap();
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
    for name in FILES {
        let room = Room::new();
        let path = room.file(name, long('a'));
        let mut offered = 0;
        for round in 0..60 {
            killed_after(&room, true, round);
            let kept = room.kept();
            for torn in kept.after_a_crash() {
                offered += 1;
                kept.put_back(&torn).unwrap();
            }
            assert!(is_whole(&fs::read(&path).unwrap()), "{name}, round {round}");
            assert!(desk(&room).is_empty());
        }
        println!("{name}: killed 60 times in place, the copy was offered {offered} times");
    }
}

fn texts_in(folder: &Path, word: &str) -> Vec<PathBuf> {
    let inside = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut found = Vec::new();
    for path in inside.map(|entry| entry.path()) {
        if path.is_dir() {
            found.extend(texts_in(&path, word));
        } else if String::from_utf8_lossy(&fs::read(&path).unwrap_or_default()).contains(word) {
            found.push(path);
        }
    }
    found
}

type Desk = Vec<(String, Vec<u8>)>;

fn desk_during_a_save(
    room: &Room,
    path: &Path,
    in_place: bool,
    is_wanted: impl Fn(&Desk) -> bool,
) -> Desk {
    let writing = room.data().join("kept").join("writing");
    let read = |name: String| Some((name.clone(), fs::read(writing.join(&name)).ok()?));
    let kept = room.kept();
    let began = Instant::now();
    loop {
        assert!(began.elapsed() < HANGS, "it was never seen on the desk");
        fs::write(path, long('a')).unwrap();
        let before = opened(path);
        let text = long('b');
        let ask = Save {
            path,
            text: &text,
            form: &before.form,
            over: &before.stamp,
            in_place,
        };
        let seen = thread::scope(|scope| {
            let saving = scope.spawn(|| save(&ask, &kept).unwrap());
            while !saving.is_finished() {
                let all: Desk = desk(room).into_iter().filter_map(read).collect();
                if is_wanted(&all) {
                    return Some(all);
                }
            }
            None
        });
        if let Some(seen) = seen {
            return seen;
        }
    }
}

fn entry_in(desk: &Desk) -> Option<&Vec<u8>> {
    let mut entries = desk.iter().filter(|(name, _)| name.ends_with(".json"));
    entries.find_map(|(_, told)| told.ends_with(b"}").then_some(told))
}

#[test]
fn a_private_file_written_by_half_gets_its_text_back_and_the_copy_is_erased() {
    let room = Room::new();
    let path = room.file(".env", long('a'));
    let has_a_copy = |all: &Desk| {
        let length = long('a').len();
        entry_in(all).is_some() && all.iter().any(|(_, bytes)| bytes.len() == length)
    };
    let left = desk_during_a_save(&room, &path, true, has_a_copy);
    assert_eq!(fs::read_to_string(&path).unwrap(), long('b'));
    assert!(
        texts_in(&room.data(), "aaaa").is_empty(),
        "a secret was left"
    );
    let writing = room.data().join("kept").join("writing");
    let lonely = writing.join("999999-1.copy");
    fs::write(&lonely, long('a')).unwrap();
    assert!(room.kept().after_a_crash().is_empty());
    assert!(!lonely.exists(), "a copy nobody knows was left");
    let half = [&long('b')[..40_000], &long('a')[40_000..]].concat();
    for answer in ["put back", "left"] {
        fs::write(&path, &half).unwrap();
        for (name, bytes) in &left {
            let nobody = |text: &str| text.replace(&format!("{}-", std::process::id()), "999999-");
            let bytes = match name.ends_with(".json") {
                true => nobody(str::from_utf8(bytes).unwrap()).into_bytes(),
                false => bytes.clone(),
            };
            fs::write(writing.join(nobody(name)), bytes).unwrap();
        }
        let kept = room.kept();
        let torn = kept.after_a_crash();
        assert_eq!(torn.len(), 1);
        match answer {
            "left" => kept.leave(&torn[0]),
            _ => kept.put_back(&torn[0]).unwrap(),
        }
        let wanted = if answer == "left" {
            half.clone()
        } else {
            long('a')
        };
        assert_eq!(fs::read_to_string(&path).unwrap(), wanted);
        assert!(
            texts_in(&room.data(), "aaaa").is_empty(),
            "{answer}: a secret was left"
        );
        assert!(kept.after_a_crash().is_empty());
    }
}

fn entry_of_a_save(room: &Room, path: &Path, in_place: bool) -> Vec<u8> {
    let seen = desk_during_a_save(room, path, in_place, |all| entry_in(all).is_some());
    entry_in(&seen).unwrap().clone()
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

#[test]
fn what_came_out_of_an_exchange_is_found_again_without_its_entry() {
    for name in FILES {
        let room = Room::new();
        let path = room.file(name, long('a'));
        let has_a_text = |all: &Desk| {
            let whole =
                |(name, bytes): &(String, Vec<u8>)| name.ends_with(".fresh") && is_whole(bytes);
            all.iter().any(whole)
        };
        let seen = desk_during_a_save(&room, &path, false, has_a_text);
        let writing = room.data().join("kept").join("writing");
        let own = format!("{}-", std::process::id());
        let (fresh, text) = seen
            .iter()
            .find(|(name, _)| name.ends_with(".fresh"))
            .unwrap();
        let fresh = fresh.replace(&own, "999999-");
        let kept = room.kept();
        kept.keep(&path, b"another\n").ok();
        let known = kept.versions(&path).len();
        for entry in [None, Some("")] {
            fs::write(writing.join(&fresh), text).unwrap();
            if let Some(entry) = entry {
                fs::write(writing.join(&fresh).with_extension("json"), entry).unwrap();
            }
            assert!(kept.after_a_crash().is_empty());
            assert!(desk(&room).is_empty(), "{name}: {:?}", desk(&room));
        }
        let found = kept.versions(&path).len() - known;
        let secrets = texts_in(&room.data(), &text_of(text)).len();
        match name {
            ".env" => assert_eq!((found, secrets), (0, 0), "a secret was left"),
            _ => assert!(found > 0, "the text is lost for the person"),
        }
    }
}

fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(&bytes[..40]).into_owned()
}

#[test]
fn a_private_link_stays_private_after_a_crash() {
    let room = Room::new();
    let shared = room.elsewhere().join("shared.dev");
    fs::write(&shared, b"KEY=0\n").unwrap();
    let path = room.project().join(".env");
    std::os::unix::fs::symlink(&shared, &path).unwrap();
    let has_a_text =
        |all: &Desk| entry_in(all).is_some() && all.iter().any(|(_, bytes)| is_whole(bytes));
    let seen = desk_during_a_save(&room, &path, false, has_a_text);
    let writing = room.data().join("kept").join("writing");
    let own = format!("{}-", std::process::id());
    let nobody = |text: &str| text.replace(&own, "999999-");
    for (name, bytes) in &seen {
        let bytes = match name.ends_with(".json") {
            true => nobody(str::from_utf8(bytes).unwrap()).into_bytes(),
            false => bytes.clone(),
        };
        fs::write(writing.join(nobody(name)), bytes).unwrap();
    }
    let kept = room.kept();
    assert!(kept.after_a_crash().is_empty());
    assert!(desk(&room).is_empty());
    assert!(
        kept.versions(&shared).is_empty(),
        "a secret went to the versions"
    );
}

#[test]
fn what_a_living_usta_writes_in_place_is_never_told_as_torn() {
    let room = Room::new();
    let path = room.file("total.txt", long('a'));
    let mut writer = writer(&room, true);
    let began = Instant::now();
    while desk(&room).is_empty() {
        assert!(began.elapsed() < HANGS, "the writer never wrote");
    }
    let torn: usize = (0..3_000).map(|_| room.kept().after_a_crash().len()).sum();
    let is_alive = writer.try_wait().unwrap().is_none();
    writer.kill().unwrap();
    writer.wait().unwrap();
    assert!(is_alive, "somebody took its copy away");
    assert_eq!(torn, 0);
    for torn in room.kept().after_a_crash() {
        room.kept().put_back(&torn).unwrap();
    }
    assert!(is_whole(&fs::read(&path).unwrap()));
}
