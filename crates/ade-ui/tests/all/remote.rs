#![cfg(feature = "driver")]

use std::fs;
use std::path::Path;
use std::process::Command;

const USTA: &str = env!("CARGO_BIN_EXE_ade-ui");
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const A_WINDOW_OF_PIXELS: usize = 100_000;

fn played(room: &Path, into: &str) -> Vec<u8> {
    let play = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/play.sh");
    let mut remote = Command::new(play);
    let remote = remote.args(["scene", "home", "--program", USTA]);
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
    let first = played(&room, "first.png");
    assert!(first.starts_with(PNG), "no picture");
    assert!(first.len() > A_WINDOW_OF_PIXELS, "{} bytes", first.len());
    assert!(
        first == played(&room, "second.png"),
        "two pictures of one scene"
    );
}
