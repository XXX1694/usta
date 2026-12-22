#![cfg(target_os = "macos")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::thread::sleep;
use std::time::{Duration, Instant};

use ade_devices::ios::Simctl;
use ade_devices::{Device, Loans};
use support::{Fake, Stage, Turn, fails, says};

const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const FOREIGN: &str = "Привет";
const OWN: &str = "the owner's own";

struct Desk {
    xcrun: Fake,
    simctl: Simctl,
    loans: Loans,
    _stage: Stage,
}

fn desk(copies: Turn) -> Desk {
    let stage = Stage::open();
    let xcrun = stage
        .fake("xcrun")
        .on("simctl list devices --json", says(SIMULATORS))
        .on(&format!("simctl pbpaste {UDID}"), says(OWN))
        .hearing(&format!("simctl pbcopy {UDID}"), copies)
        .build();
    let axe = stage
        .fake("axe")
        .on(
            &format!("type --stdin --udid {UDID}"),
            fails("Error: The US keyboard layout has no key for the character 'П'."),
        )
        .build();
    let loans = Loans::default();
    let simctl =
        Simctl::with(xcrun.program().with(&["simctl"]), Some(axe.program())).lending(loans.clone());
    Desk {
        xcrun,
        simctl,
        loans,
        _stage: stage,
    }
}

impl Desk {
    fn heard_once_it_is(&self, wanted: &str) {
        let asked = Instant::now();
        while self.xcrun.heard() != wanted {
            assert!(
                asked.elapsed() < Duration::from_secs(1),
                "{:?} after {:?}",
                self.xcrun.heard(),
                self.xcrun.calls()
            );
            sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn quitting_right_after_a_paste_puts_the_old_text_back() {
    let desk = desk(says(""));
    let mut device = desk.simctl.attach(UDID).unwrap();
    device.type_text(FOREIGN, None).unwrap();
    assert_eq!(desk.xcrun.heard(), FOREIGN);

    desk.loans.call_in();

    desk.heard_once_it_is(&format!("{FOREIGN}{OWN}"));
    assert_eq!(desk.loans.outstanding(), 0);
    sleep(Duration::from_millis(1700));
    assert_eq!(desk.xcrun.heard(), format!("{FOREIGN}{OWN}"), "only once");
}

#[test]
fn a_simulator_that_goes_off_gets_its_old_text_first() {
    let desk = desk(says(""));
    let mut device = desk.simctl.attach(UDID).unwrap();
    device.type_text(FOREIGN, None).unwrap();

    desk.simctl.shut_down_unwaited(UDID).unwrap();

    desk.heard_once_it_is(&format!("{FOREIGN}{OWN}"));
    let calls = desk.xcrun.calls_once_there_are(5);
    assert_eq!(
        calls[calls.len() - 2..],
        [
            format!("simctl pbcopy {UDID}"),
            format!("simctl shutdown {UDID}")
        ]
    );
    assert!(!calls.iter().any(|call| call.contains(OWN)));
}

#[test]
fn a_device_that_is_let_go_waits_for_its_old_text() {
    let desk = desk(says(""));
    let mut device = desk.simctl.attach(UDID).unwrap();
    device.type_text(FOREIGN, None).unwrap();
    device.stop().unwrap();
    assert_eq!(desk.xcrun.heard(), format!("{FOREIGN}{OWN}"));

    let begun = Instant::now();
    device.stop().unwrap();
    assert!(begun.elapsed() < Duration::from_millis(200));
}

#[test]
fn a_text_that_could_not_be_put_there_is_undone_at_once_and_not_later() {
    let desk = desk(fails("Error: the pasteboard is busy."));
    let mut device = desk.simctl.attach(UDID).unwrap();

    device.type_text(FOREIGN, None).unwrap_err();

    assert_eq!(desk.xcrun.heard(), format!("{FOREIGN}{OWN}"));
    assert_eq!(desk.loans.outstanding(), 0);
    let calls = desk.xcrun.calls().len();
    device.stop().unwrap();
    assert_eq!(desk.xcrun.calls().len(), calls, "nothing is left to undo");
}
