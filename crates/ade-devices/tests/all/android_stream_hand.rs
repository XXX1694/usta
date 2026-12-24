use std::time::{Duration, Instant};

use crate::support::Fake;
use crate::support::emulator::{Emulator, until};
use crate::support::stream::{PASTE, Rig, attached, finger, newest, sideways, state};
use ade_devices::live::{
    Act, Button, Key, Modifiers, Pace, Phase, Place, Press, Side, State, Touch,
};
use ade_devices::{Node, Target};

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

    let turned = sideways(9);
    emulator.show(turned);
    until("the turned picture", || {
        newest(&live).is_some_and(|picture| picture.size == turned.size)
    });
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
        live,
        adb,
        stage: _stage,
        ..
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
        live,
        adb,
        stage: _stage,
        ..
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
