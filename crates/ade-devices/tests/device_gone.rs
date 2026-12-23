#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::Cursor;
use std::sync::{Arc, Mutex};

use ade_devices::Device;
use ade_devices::android::Sdk;
use ade_devices::live::{Live, Pace, State, polled};
use image::{ImageFormat, Rgb, RgbImage};
use support::emulator::until;
use support::{Stage, Turn, fails, prints};

const SHOT: &str = "-s emulator-5554 exec-out screencap -p";
const MACHINERY: [&str; 8] = [
    "adb",
    "emulator-5554",
    "os error",
    "failed:",
    "error:",
    "exit",
    "Install it",
    "No such",
];

fn shot() -> Turn {
    let mut bytes = Cursor::new(Vec::new());
    let picture = RgbImage::from_pixel(64, 128, Rgb([9, 90, 200]));
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    prints(bytes.get_ref())
}

fn state(live: &Live) -> State {
    live.status().borrow().state.clone()
}

fn told_when_it_goes(turns: &[Turn], goes: impl FnOnce(&Stage)) -> String {
    let stage = Stage::open();
    let adb = stage.fake("adb").in_turns(SHOT, turns).build();
    let device = Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap();
    let device: Box<dyn Device> = Box::new(device);
    let live = polled(Arc::new(Mutex::new(device)), "Pixel 9 Pro", "slow");
    live.pace(Pace::Full);
    until("the first picture", || state(&live) == State::Live);
    goes(&stage);
    until("the loss", || matches!(state(&live), State::Lost { .. }));
    match state(&live) {
        State::Lost { why, retrying } => {
            assert!(retrying, "it may come back");
            why
        }
        other => panic!("{other:?}"),
    }
}

fn is_plain(why: &str) {
    for word in MACHINERY {
        assert!(!why.contains(word), "{word} in {why:?}");
    }
    assert!(why.len() <= 90, "{why:?}");
}

#[test]
fn a_device_that_goes_away_in_the_middle_is_told_in_plain_words() {
    let gone = fails("adb: device 'emulator-5554' not found");
    let why = told_when_it_goes(&[shot(), gone], |_| {});
    is_plain(&why);
    assert_eq!(why, "It does not answer. It may have been closed.");
}

#[test]
fn tools_that_are_removed_in_the_middle_are_told_in_plain_words() {
    let why = told_when_it_goes(&[shot()], |stage| {
        std::fs::remove_file(stage.path().join("adb")).unwrap();
    });
    is_plain(&why);
    assert_eq!(why, "Its tools are no longer on this Mac.");
}
