#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use ade_devices::Target;
use ade_devices::live::{Act, Area, Button, Pace, Pixels, State, Turn};
use support::emulator::{Emulator, Shown, TOKEN, until};
use support::stream::{Rig, attached, attached_showing, newest, shade, sideways, state};

#[test]
fn the_newest_picture_is_read_where_the_emulator_wrote_it() {
    let emulator = Emulator::start();
    let Rig { live, .. } = attached(&emulator);
    assert!(newest(&live).is_none(), "nobody looks yet");

    live.pace(Pace::Full);
    until("a picture", || shade(&live) == Some(1));
    assert_eq!(state(&live), State::Live);
    let source = live.status().borrow().source.clone();
    assert_eq!(
        (source.name.as_str(), source.not_the_best),
        ("Emulator stream", None)
    );

    emulator.show(sideways(7));
    until("the turned picture", || {
        newest(&live).is_some_and(|picture| picture.size == (256, 128))
    });
    let picture = newest(&live).unwrap();
    let Pixels::Rgba { memory, stride } = &picture.pixels else {
        panic!("not a mapped picture");
    };
    assert_eq!((picture.size, *stride), ((256, 128), 1024));
    assert!(memory.bytes().iter().all(|byte| *byte == 7));
    assert_eq!(
        (picture.turn, picture.held),
        (Turn::Upright, Turn::ThreeQuarters)
    );
    assert!(!picture.lasts);

    let files = emulator.notes(|notes| notes.files.clone());
    assert!(files.iter().all(|file| !file.exists()), "{files:?}");
    assert_eq!(
        emulator.notes(|notes| notes.asked_for.last().copied()),
        Some((0, 0))
    );
}

#[test]
fn a_resting_view_closes_the_stream_and_a_small_one_asks_for_less() {
    let emulator = Emulator::start();
    let Rig { live, .. } = attached(&emulator);
    let watching = || emulator.notes(|notes| notes.watching);
    live.pace(Pace::Low);
    until("the small stream", || watching() == 1);
    assert_eq!(
        emulator.notes(|notes| notes.asked_for.last().copied()),
        Some((960, 960))
    );
    until("a picture", || newest(&live).is_some());
    let before = newest(&live).unwrap().number;
    let begun = Instant::now();
    for shade in 2..60 {
        emulator.show(sideways(shade));
        std::thread::sleep(Duration::from_millis(10));
    }
    let shown = newest(&live).unwrap().number - before;
    let most = begun.elapsed().as_millis() as u64 / 200 + 1;
    assert!(shown <= most, "{shown} pictures, at most {most} are due");
    until("the last picture", || shade(&live) == Some(59));

    live.pace(Pace::Paused);
    until("the end of the stream", || watching() == 0);
}

#[test]
fn an_emulator_that_just_booted_is_said_to_be_slow_until_its_first_picture() {
    let emulator = Emulator::just_booted();
    let Rig { live, .. } = attached(&emulator);
    live.hand().send(Act::Button(Button::Home));
    until(
        "the words",
        || matches!(state(&live), State::Starting(step) if step.contains("slow")),
    );
    live.pace(Pace::Full);
    until("a picture", || newest(&live).is_some());
    assert_eq!(state(&live), State::Live);
}

#[test]
fn every_row_of_a_picture_starts_where_metal_can_read_it() {
    let emulator = Emulator::start();
    let odd = Shown {
        size: (131, 262),
        rotation: 0,
        shade: 4,
    };
    emulator.show(odd);
    let Rig { live, .. } = attached(&emulator);
    live.pace(Pace::Full);
    until("a picture", || shade(&live) == Some(4));
    assert_eq!(newest(&live).unwrap().size, (128, 256));

    let turned = Shown {
        size: (262, 131),
        rotation: 3,
        shade: 6,
    };
    emulator.show(turned);
    until("the turned picture", || {
        newest(&live).is_some_and(|picture| picture.size == (260, 130))
    });
    assert_eq!(newest(&live).unwrap().held, Turn::Quarter);
    assert_eq!(shade(&live), Some(6));
}

#[test]
fn a_restart_opens_everything_anew() {
    let emulator = Emulator::start();
    let Rig { live, .. } = attached(&emulator);
    live.pace(Pace::Full);
    until("a picture", || newest(&live).is_some());
    let opened = || emulator.notes(|notes| notes.files.len());
    let before = opened();
    let number = newest(&live).unwrap().number;
    live.restart();
    until("another stream", || opened() > before);
    until("another picture", || newest(&live).unwrap().number > number);
    assert_eq!(state(&live), State::Live);
}

#[test]
fn a_lost_stream_comes_back_and_a_dead_emulator_closes_the_screen() {
    let mut emulator = Emulator::start();
    let Rig { live, .. } = attached(&emulator);
    live.pace(Pace::Full);
    until("a picture", || newest(&live).is_some());
    let mut status = live.status();
    status.borrow_and_update();
    emulator.sever();
    until("the loss", || status.has_changed().unwrap());
    let lost = status.borrow_and_update().state.clone();
    assert!(
        matches!(lost, State::Lost { retrying: true, .. }),
        "{lost:?}"
    );
    emulator.show(sideways(5));
    until("the way back", || {
        state(&live) == State::Live && shade(&live) == Some(5)
    });

    emulator.die();
    until("the end", || matches!(state(&live), State::Closed(_)));
    assert_eq!(
        state(&live),
        State::Closed("The emulator has closed.".to_owned())
    );
}

#[test]
fn without_a_stream_the_screenshots_say_why() {
    let why = |emulator: &Emulator| {
        let Rig { live, adb, .. } = attached(emulator);
        let source = live.status().borrow().source.clone();
        assert_eq!(source.name, "Screenshots");
        assert!(!format!("{:?} {:?}", adb.calls(), source).contains(TOKEN));
        source.not_the_best.unwrap()
    };
    assert_eq!(
        why(&Emulator::refusing("16")),
        "This emulator does not let Usta in, screenshots instead"
    );
    assert!(why(&Emulator::refusing("12")).starts_with("This emulator is too old"));
    let gone = Emulator::start();
    std::fs::remove_file(&gone.discovery).unwrap();
    assert!(why(&gone).starts_with("This emulator offers no live stream"));
}

#[test]
fn an_element_is_found_on_a_picture_that_turned_without_its_page() {
    let emulator = Emulator::start();
    let mut rig = attached(&emulator);
    rig.device.tree().unwrap();
    let whole = Target::Point { x: 270, y: 1200 };
    let upright = rig.device.place_of(&whole).unwrap();
    assert_eq!((upright.left, upright.top), (0.25, 0.5));

    rig.live.pace(Pace::Full);
    emulator.show(sideways(3));
    until("the turned picture", || shade(&rig.live) == Some(3));
    let lying = rig.device.place_of(&whole).unwrap();
    assert_eq!(
        lying,
        Area {
            left: 0.5,
            top: 0.75,
            ..Area::default()
        }
    );

    let page = include_str!("fixtures/login_dump.xml").replace("rotation=\"0\"", "rotation=\"1\"");
    let mut turned = attached_showing(&emulator, &page);
    turned.device.tree().unwrap();
    turned.live.pace(Pace::Full);
    until("a picture", || newest(&turned.live).is_some());
    assert_eq!(turned.device.place_of(&whole), Some(upright));
}
