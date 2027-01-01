#![cfg(feature = "driver")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const USTA: &str = env!("CARGO_BIN_EXE_ade-ui");
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const A_WINDOW_OF_PIXELS: usize = 100_000;

fn scripts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts")
}

fn played(asked: &[&str], room: &Path, into: &str) -> Vec<u8> {
    let mut remote = Command::new(scripts().join("play.sh"));
    let remote = remote.args(asked).args(["--program", USTA]);
    let told = remote.arg("--out").arg(room.join(into)).output().unwrap();
    let said = String::from_utf8_lossy(&told.stderr);
    assert!(told.status.success(), "{said}");
    let picture = String::from_utf8(told.stdout).unwrap();
    assert_eq!(Path::new(picture.trim()), room.join(into));
    fs::read(room.join(into)).unwrap()
}

#[test]
fn the_remote_plays_a_scene_of_the_real_usta_into_the_same_picture_twice() {
    let room = tempfile::tempdir().unwrap();
    let room = room.path().canonicalize().unwrap();
    let home = ["scene", "home"];
    let first = played(&home, &room, "first.png");
    assert!(first.starts_with(PNG), "no picture");
    assert!(first.len() > A_WINDOW_OF_PIXELS, "{} bytes", first.len());
    assert!(
        first == played(&home, &room, "second.png"),
        "two pictures of one scene"
    );
}

#[test]
fn the_remote_plays_a_turn_of_the_story_by_the_clock_of_the_script_and_not_of_the_wall() {
    let room = tempfile::tempdir().unwrap();
    let room = room.path().canonicalize().unwrap();
    let a_turn = scripts().join("shots/minute-5-changes.txt");
    let story = ["steps", a_turn.to_str().unwrap()];
    let first = played(&story, &room, "first.png");
    assert!(first.len() > A_WINDOW_OF_PIXELS, "{} bytes", first.len());
    assert!(
        first == played(&story, &room, "second.png"),
        "two pictures of one story: the time of its day or of its turn came from the wall"
    );
}
