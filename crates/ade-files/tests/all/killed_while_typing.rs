use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ade_files::{Basis, Draft, Drafts, at_start};

use crate::support::{Room, is_secret, opened};

const PLACE: &str = "USTA_TEST_TYPES_HERE";
const BESIDE: &str = "USTA_TEST_TYPES_BESIDE";
const TURNS: usize = 300;
const HANGS: Duration = Duration::from_secs(120);
const ROUNDS: u64 = 40;

fn typed(turn: usize) -> String {
    format!("typed {turn}\n").repeat(3_000 + turn % 7 * 900)
}

fn turn_of(text: &str) -> usize {
    let first = text.lines().next().unwrap();
    first.strip_prefix("typed ").unwrap().parse().unwrap()
}

#[test]
fn the_typist_that_is_killed() {
    let Some(room) = env::var_os(PLACE).map(PathBuf::from) else {
        return;
    };
    let path = room.join("project").join("total.txt");
    let drafts = Drafts::new(room.join("data").join("drafts"), is_secret);
    let basis = Basis::found(&opened(&path));
    let mut turn = 0;
    loop {
        turn += 1;
        let text = typed(turn);
        let draft = Draft {
            path: &path,
            text: &text,
            basis: &basis,
            cursors: &[],
        };
        drafts.keep(drafts.next(), &draft).unwrap();
        fs::write(room.join("written"), turn.to_string()).unwrap();
    }
}

fn written(place: &Path) -> Option<usize> {
    fs::read_to_string(place.join("written")).ok()?.parse().ok()
}

#[test]
fn whatever_was_written_last_is_there_after_the_kill() {
    let mut turns = Vec::new();
    for round in 0..ROUNDS {
        let room = Room::new();
        let path = room.file("total.txt", b"one\n");
        let place = room.project().parent().unwrap().to_owned();
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "killed_while_typing::the_typist_that_is_killed"])
            .env(PLACE, &place)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let began = Instant::now();
        while written(&place).is_none() {
            assert!(began.elapsed() < HANGS, "nothing was ever written");
        }
        thread::sleep(Duration::from_micros(round * 1_733 % 20_000));
        child.kill().unwrap();
        child.wait().unwrap();
        let left = room.drafts().left();
        assert_eq!(left.len(), 1, "round {round}");
        let turn = turn_of(&left[0].text);
        assert_eq!(left[0].text, typed(turn), "round {round}: a torn draft");
        assert!(written(&place).is_none_or(|known| turn >= known));
        assert_eq!(&*left[0].basis.text, "one\n");
        assert_eq!(left[0].path, path);
        turns.push(turn);
    }
    println!("killed {ROUNDS} times, the draft was number {turns:?}");
}

#[test]
fn the_typist_beside_another_start() {
    let Some(room) = env::var_os(BESIDE).map(PathBuf::from) else {
        return;
    };
    let path = room.join("project").join("total.txt");
    let drafts = Drafts::new(room.join("data").join("drafts"), is_secret);
    for turn in 1..=TURNS {
        let (text, before) = (typed(turn), opened(&path));
        let basis = Basis::found(&before);
        let draft = Draft {
            path: &path,
            text: &text,
            basis: &basis,
            cursors: &[],
        };
        drafts.keep(drafts.next(), &draft).unwrap();
        let left = drafts.of(&path).expect("the draft is gone");
        assert!(left.text == text, "turn {turn}: another draft");
        assert!(
            *left.basis.text == *before.text,
            "turn {turn}: its base is gone"
        );
        fs::write(&path, &text).unwrap();
    }
}

#[test]
fn another_start_beside_a_living_one_leaves_its_drafts_alone() {
    let room = Room::new();
    room.file("total.txt", b"one\n");
    let place = room.project().parent().unwrap().to_owned();
    let mut typist = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "killed_while_typing::the_typist_beside_another_start",
        ])
        .env(BESIDE, &place)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut starts = 0;
    while typist.try_wait().unwrap().is_none() {
        at_start(&room.kept(), &room.drafts(), |file| fs::remove_file(file));
        starts += 1;
    }
    let told = typist.wait_with_output().unwrap();
    let words = String::from_utf8_lossy(&told.stdout).into_owned();
    println!("{starts} starts beside {TURNS} drafts");
    assert!(told.status.success(), "after {starts} starts: {words}");
}
