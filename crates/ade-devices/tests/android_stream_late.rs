#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ade_devices::live::{Pace, Phase, State};
use image::{ImageFormat, Rgb, RgbImage};
use support::emulator::{Emulator, until};
use support::stream::{
    DISCOVERY, Rig, STARTED, attached, attached_through, finger, shade, sideways, state,
};
use support::{Stage, Turn, fails, prints, says};

const PAGE: &str = include_str!("fixtures/login_dump.xml");
const SHOT: &str = "-s emulator-5554 exec-out screencap -p";

fn shot() -> Turn {
    let mut bytes = Cursor::new(Vec::new());
    let picture = RgbImage::from_pixel(64, 128, Rgb([9, 90, 200]));
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    prints(bytes.get_ref())
}

fn why(rig: &Rig) -> String {
    let status = rig.live.status();
    let source = status.borrow().source.clone();
    source.not_the_best.unwrap_or_default()
}

fn name(rig: &Rig) -> String {
    rig.live.status().borrow().source.name.clone()
}

fn silent_at_first(emulator: &Emulator, started: &[Turn]) -> Rig {
    emulator.sleeps(true);
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(STARTED, started)
        .on(SHOT, shot());
    attached_through(emulator, PAGE, adb, stage)
}

#[test]
fn an_emulator_that_was_still_starting_gets_its_live_picture_by_itself() {
    let emulator = Emulator::start();
    let rig = silent_at_first(&emulator, &[says("\n"), says("1\n")]);
    assert_eq!(name(&rig), "Screenshots");
    assert_eq!(why(&rig), "Android is still starting, screenshots for now");

    rig.live.pace(Pace::Full);
    until("a screenshot", || state(&rig.live) == State::Live);
    let states = Arc::new(Mutex::new(Vec::new()));
    let (heard, mut status) = (Arc::clone(&states), rig.live.status());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let listening = thread::spawn(move || {
        runtime.block_on(async {
            while status.changed().await.is_ok() {
                let now = status.borrow_and_update().state.clone();
                heard.lock().unwrap().push(now);
            }
        });
    });
    emulator.show(sideways(7));
    emulator.sleeps(false);
    until("the live picture", || shade(&rig.live) == Some(7));
    assert_eq!(name(&rig), "Emulator stream");
    assert_eq!(why(&rig), "");
    let flickers = states.lock().unwrap().iter().any(|it| *it != State::Live);
    assert!(!flickers, "{:?}", states.lock().unwrap());

    rig.live.hand().send(finger(Phase::Down, 0.25, 0.5));
    rig.live.hand().send(finger(Phase::Up, 0.25, 0.5));
    let events = emulator.events_once(3);
    assert!(events[1].starts_with("finger 0 down"), "{events:?}");
    drop(rig);
    listening.join().unwrap();
}

#[test]
fn nobody_looks_so_nobody_asks_and_the_first_look_brings_the_live_picture() {
    let emulator = Emulator::start();
    let rig = silent_at_first(&emulator, &[says("1\n")]);
    assert_eq!(
        why(&rig),
        "This emulator's live stream does not answer, screenshots for now"
    );
    emulator.sleeps(false);
    until("the first connection to end", || {
        emulator.notes(|notes| notes.connected) == 0
    });
    let asked = emulator.notes(|notes| notes.calls.len());
    thread::sleep(Duration::from_secs(4));
    assert_eq!(emulator.notes(|notes| notes.calls.len()), asked);

    rig.live.pace(Pace::Low);
    until("the live picture", || name(&rig) == "Emulator stream");
}

#[test]
fn an_emulator_that_does_not_answer_is_not_explained_with_a_command() {
    let stage = Stage::open();
    let adb = stage.fake("adb").on(DISCOVERY, fails("error: closed"));
    let rig = attached_through(&Emulator::start(), PAGE, adb, stage);
    assert_eq!(
        why(&rig),
        "This emulator does not answer, screenshots for now"
    );
}

#[test]
fn an_emulator_that_never_lets_usta_in_says_so_and_is_asked_once() {
    let emulator = Emulator::refusing("16");
    let rig = attached(&emulator);
    rig.live.pace(Pace::Full);
    thread::sleep(Duration::from_secs(5));
    assert_eq!(
        why(&rig),
        "This emulator does not let Usta in, screenshots instead"
    );
    assert_eq!(emulator.notes(|notes| notes.turned_away), 1);
}
