#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::Device;
use ade_devices::android::Sdk;
use ade_devices::live::{Act, Live, Pace, Phase, Place, State, Touch};
use support::emulator::{Emulator, until};
use support::{Stage, says};

const OWN: &str = "the owner's own";
const ALL_UP: &str = "finger 0 up at 0,0 + finger 1 up at 0,0";

fn attached(emulator: &Emulator) -> (Live, Stage) {
    let stage = Stage::open();
    let path = format!("{}\r\nOK\r\n", emulator.discovery.display());
    let adb = stage
        .fake("adb")
        .on("-s emulator-5554 emu avd discoverypath", says(&path))
        .build();
    let device = Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap();
    (device.live().unwrap(), stage)
}

fn is_lost(live: &Live) -> bool {
    matches!(live.status().borrow().state, State::Lost { .. })
}

#[test]
fn a_finger_is_lifted_when_the_view_closes_after_the_stream_was_lost() {
    let emulator = Emulator::start();
    let (live, _stage) = attached(&emulator);
    live.pace(Pace::Full);
    until("a picture", || live.pictures().borrow().is_some());
    let down = Touch::one(Phase::Down, Place::new(0.5, 0.5));
    live.hand().send(Act::Touch(down));
    emulator.events_once(2);

    emulator.sever();
    until("the loss", || is_lost(&live));
    live.close();

    assert_eq!(emulator.events_once(3)[2..], [ALL_UP]);
    until("the farewell", || {
        emulator.notes(|notes| notes.connected) == 0
    });
}

#[test]
fn a_borrowed_clipboard_is_put_back_after_the_stream_was_lost() {
    for closes in [false, true] {
        let emulator = Emulator::start();
        emulator.notes(|notes| notes.clipboard = OWN.to_owned());
        let clipboard = || emulator.notes(|notes| notes.clipboard.clone());
        let (live, _stage) = attached(&emulator);
        live.hand().send(Act::Text("Привет".to_owned()));
        until("the paste", || clipboard() == "Привет");

        emulator.sever();
        until("the loss", || is_lost(&live));
        if closes {
            live.close();
        }

        until("the old clipboard", || clipboard() == OWN);
    }
}
