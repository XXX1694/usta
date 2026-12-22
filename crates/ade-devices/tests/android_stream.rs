#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::android::Sdk;
use ade_devices::live::{
    Act, Area, Button, Key, Live, Modifiers, Pace, Phase, Picture, Pixels, Place, Press, Side,
    State, Touch, Turn,
};
use ade_devices::{Device, Node, Target};
use support::emulator::{Emulator, Shown, TOKEN, until};
use support::{Fake, Stage, says};

const DISCOVERY: &str = "-s emulator-5554 emu avd discoverypath";
const DUMP: &str = "-s emulator-5554 exec-out uiautomator dump /dev/tty";

struct Rig {
    live: Live,
    device: Box<dyn Device>,
    adb: Fake,
    _stage: Stage,
}

const PASTE: &str = "-s emulator-5554 shell input keyevent 279";
const TAP: &str = "-s emulator-5554 shell input tap 540 706";

fn attached(emulator: &Emulator) -> Rig {
    let page = include_str!("fixtures/login_dump.xml");
    attached_showing(emulator, page)
}

fn attached_showing(emulator: &Emulator, page: &str) -> Rig {
    let stage = Stage::open();
    let path = format!("{}\r\nOK\r\n", emulator.discovery.display());
    let adb = stage
        .fake("adb")
        .on(DISCOVERY, says(&path))
        .on(DUMP, says(page))
        .on(PASTE, says(""))
        .on(TAP, says(""))
        .build();
    let device = Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap();
    Rig {
        live: device.live().unwrap(),
        device: Box::new(device),
        adb,
        _stage: stage,
    }
}

fn state(live: &Live) -> State {
    live.status().borrow().state.clone()
}

fn newest(live: &Live) -> Option<Arc<Picture>> {
    live.pictures().borrow().clone()
}

fn shade(live: &Live) -> Option<u8> {
    let picture = newest(live)?;
    let Pixels::Rgba { memory, .. } = &picture.pixels else {
        return None;
    };
    memory.bytes().first().copied()
}

fn finger(phase: Phase, x: f32, y: f32) -> Act {
    Act::Touch(Touch::one(phase, Place::new(x, y)))
}

fn sideways(shade: u8) -> Shown {
    Shown {
        size: (256, 128),
        rotation: 1,
        shade,
    }
}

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
    until("the turned picture", || shade(&live) == Some(7));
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
fn touches_land_on_the_panel_through_the_turn_of_the_picture() {
    let emulator = Emulator::start();
    let Rig { live, .. } = attached(&emulator);
    live.pace(Pace::Full);
    until("a picture", || newest(&live).is_some());
    live.hand().send(finger(Phase::Down, 0.25, 0.5));
    live.hand().send(finger(Phase::Up, 0.25, 0.75));
    let events = emulator.events_once(3);
    assert_eq!(
        events,
        [
            "finger 0 up at 0,0 + finger 1 up at 0,0",
            "finger 0 down at 32,128",
            "finger 0 up at 32,192",
        ]
    );

    emulator.show(sideways(9));
    until("the turned picture", || shade(&live) == Some(9));
    let pinch = Touch::two(Phase::Down, Place::new(0.25, 0.5), Place::new(0.75, 0.5));
    live.hand().send(Act::Touch(pinch));
    let events = emulator.events_once(4);
    assert_eq!(
        events[3],
        "finger 0 down at 64,64 + finger 1 down at 64,192"
    );
}

#[test]
fn a_finger_is_taken_away_when_the_view_lets_go_or_closes() {
    let emulator = Emulator::start();
    let Rig { live, .. } = attached(&emulator);
    live.pace(Pace::Full);
    until("a picture", || newest(&live).is_some());
    live.hand().send(finger(Phase::Down, 0.5, 0.5));
    emulator.events_once(2);
    live.hand().let_go();
    let away = &emulator.events_once(8)[2..];
    assert_eq!(away[..3], ["raw 3 47 0", "raw 3 55 2", "raw 0 0 0"]);
    assert_eq!(away[3], "finger 0 up at 64,128");
    assert_eq!(away[4..], ["raw 3 47 0", "raw 3 55 0"]);

    live.hand().send(finger(Phase::Down, 0.5, 0.5));
    emulator.events_once(9);
    live.close();
    assert_eq!(emulator.events_once(15)[12], "finger 0 up at 64,128");
    assert!(matches!(state(&live), State::Closed(_)));
    until("the farewell", || {
        emulator.notes(|notes| notes.connected) == 0
    });
}

#[test]
fn text_goes_in_short_pieces_and_foreign_letters_through_the_clipboard() {
    let emulator = Emulator::start();
    emulator.notes(|notes| notes.clipboard = "the owner's own".to_owned());
    let Rig {
        live, adb, _stage, ..
    } = attached(&emulator);
    live.hand().send(Act::Text("wifi 100% ok".to_owned()));
    let events = emulator.events_once(3);
    assert_eq!(events[1..], ["types \"wifi 10\"", "types \"0% ok\""]);

    live.hand().send(Act::Text("Привет".to_owned()));
    until("the paste", || pastes(&adb) == 1);
    let clipboard = || emulator.notes(|notes| notes.clipboard.clone());
    assert_eq!(clipboard(), "Привет");
    until("the old clipboard", || clipboard() == "the owner's own");
}

fn pastes(adb: &Fake) -> usize {
    let is_paste = |call: &&String| *call == PASTE;
    adb.calls().iter().filter(is_paste).count()
}

#[test]
fn a_text_of_mixed_letters_takes_one_way_so_that_none_overtakes_another() {
    let emulator = Emulator::start();
    let Rig {
        live, adb, _stage, ..
    } = attached(&emulator);
    let types = |letters: &str| {
        for letter in letters.chars() {
            live.hand().send(Act::Text(letter.to_string()));
            until("the letter", || live.hand().is_idle());
        }
    };
    types("ab");
    assert_eq!(emulator.events_once(3)[1..], ["types \"a\"", "types \"b\""]);
    let begun = Instant::now();
    types("в, У");
    assert!(begun.elapsed() >= Duration::from_millis(4 * 120));
    assert_eq!(pastes(&adb), 4);
    types("\n");
    let events = emulator.events_once(4);
    assert_eq!(
        events[3..],
        ["types \"\\n\""],
        "nothing was typed in between"
    );
}

#[test]
fn keys_buttons_and_turns_reach_the_emulator() {
    let emulator = Emulator::start();
    let Rig { live, .. } = attached(&emulator);
    let copy = Press {
        key: Key::Letter('c'),
        with: Modifiers {
            command: true,
            ..Modifiers::default()
        },
    };
    live.hand().send(Act::Press(copy));
    let buttons = live.status().borrow().source.grip.buttons.clone();
    assert_eq!(
        buttons,
        [Button::Back, Button::Home, Button::Recents, Button::Lock]
    );
    live.hand().send(Act::Button(Button::Recents));
    live.hand().send(Act::Button(Button::Louder));
    let events = emulator.events_once(6);
    assert_eq!(events[1..4], ["key 29 down", "key 46 press", "key 29 up"]);
    assert_eq!(events[4..], ["AppSwitch press", "AudioVolumeUp press"]);

    live.hand().send(Act::Turn(Side::Left));
    let left: Vec<u8> = [0.0_f32, 0.0, 90.0]
        .iter()
        .flat_map(|angle| angle.to_le_bytes())
        .collect();
    until("the turn", || {
        emulator.notes(|notes| notes.at_once && notes.angles.ends_with(&left))
    });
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

fn field_in(page: &Node) -> Option<String> {
    let own = page.is_field().then(|| page.reference.clone());
    own.or_else(|| page.children.iter().find_map(field_in))
}

#[test]
fn a_press_is_a_pure_finger_because_the_panel_of_an_emulator_counts_as_a_pen() {
    let emulator = Emulator::start();
    let mut rig = attached(&emulator);
    let _watched = rig.live.attend();
    until("a picture", || newest(&rig.live).is_some());
    let page = rig.device.tree().unwrap();
    let field = field_in(&page).unwrap();
    rig.device.tap(&Target::Element(field.clone())).unwrap();
    rig.device.type_text("Привет", Some(&field)).unwrap();
    let calls = rig.adb.calls();
    let tapped = calls
        .iter()
        .position(|call| call.contains("shell input tap"));
    let pasted = calls.iter().position(|call| call == PASTE);
    assert!(tapped.is_some() && tapped < pasted, "{calls:?}");
    let events = emulator.events_once(1);
    assert!(
        !events.iter().any(|event| event.contains("down at")),
        "{events:?}"
    );
}
