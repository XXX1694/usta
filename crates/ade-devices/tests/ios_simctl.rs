#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use ade_devices::ios::{Simctl, Simulator, parse_devices};
use ade_devices::{Device, DeviceError};
use support::{Fake, Script, Stage, fails, lines, says, stalls};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const BOOTED: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const SHUT_DOWN: &str = "0A1B2C3D-2222-4AAA-8BBB-000000000002";
const UNAVAILABLE: &str = "0A1B2C3D-3333-4AAA-8BBB-000000000003";
const LIST: &str = "simctl list devices --json";
const ALREADY_BOOTED: &str = "An error was encountered processing the command (domain=com.apple.CoreSimulator.SimError, code=405):\n\
    Unable to boot device in current state: Booted\n";
const ALREADY_SHUT_DOWN: &str = "An error was encountered processing the command (domain=com.apple.CoreSimulator.SimError, code=405):\n\
    Unable to shutdown device in current state: Shutdown\n";
const GENEROUS: Duration = Duration::from_secs(20);

fn simulator(udid: &str, name: &str, runtime: &str, booted: bool) -> Simulator {
    Simulator {
        udid: udid.to_owned(),
        name: name.to_owned(),
        runtime: runtime.to_owned(),
        booted,
    }
}

fn xcrun(stage: &Stage) -> Script {
    stage.fake("xcrun").on(LIST, says(SIMULATORS))
}

fn simctl(xcrun: &Fake) -> Simctl {
    Simctl::with(xcrun.program().with(&["simctl"]), None)
}

#[test]
fn parse_devices_keeps_available_simulators_with_readable_runtimes() {
    let simulators = parse_devices(SIMULATORS).unwrap();

    assert_eq!(
        simulators,
        [
            simulator(BOOTED, "Shop iPhone 17 Pro", "iOS 26.4", true),
            simulator(SHUT_DOWN, "Shop SE", "iOS 26.4", false),
            simulator(
                "0A1B2C3D-4444-4AAA-8BBB-000000000004",
                "Shop iPad Air",
                "iOS 18.6",
                false
            ),
        ]
    );
    assert!(
        simulators
            .iter()
            .all(|simulator| simulator.udid != UNAVAILABLE)
    );
}

#[test]
fn parse_devices_reads_other_runtime_names() {
    let json = r#"{"devices": {
        "com.apple.CoreSimulator.SimRuntime.tvOS-26-0": [{"udid": "A", "name": "TV", "state": "Booted", "isAvailable": true}],
        "com.apple.CoreSimulator.SimRuntime.visionOS": [{"udid": "B", "name": "Headset", "isAvailable": true}],
        "iOS 12.1": [{"udid": "C", "name": "Old", "state": "Shutdown", "isAvailable": true}],
        "com.apple.CoreSimulator.SimRuntime.iOS-17-0-1": [
            {"udid": "D", "name": "Text flag", "isAvailable": "YES"},
            {"name": "No udid", "isAvailable": true},
            {"udid": "E", "name": "No flag"}
        ]
    }}"#;

    let simulators = parse_devices(json).unwrap();

    assert_eq!(
        simulators,
        [
            simulator("A", "TV", "tvOS 26.0", true),
            simulator("B", "Headset", "visionOS", false),
            simulator("C", "Old", "iOS 12.1", false),
        ]
    );
}

#[test]
fn parse_devices_rejects_what_simctl_would_not_print() {
    for json in [
        "",
        "[]",
        "{\"devices\": []}",
        "{\"devices\": {\"iOS\": {}}}",
    ] {
        let error = parse_devices(json).unwrap_err();
        assert!(matches!(&error, DeviceError::Parse(_)), "{json}: {error:?}");
    }
    assert!(parse_devices("{\"devices\": {}}").unwrap().is_empty());
}

#[test]
fn simulators_asks_simctl_for_json() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();

    let simulators = simctl(&xcrun).simulators().unwrap();

    assert_eq!(simulators.len(), 3);
    assert_eq!(xcrun.calls(), lines(&[LIST]));
}

#[test]
fn boot_boots_and_waits_for_the_boot_status() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();

    simctl(&xcrun).boot(SHUT_DOWN, GENEROUS).unwrap();

    assert_eq!(
        xcrun.calls(),
        lines(&[
            &format!("simctl boot {SHUT_DOWN}"),
            &format!("simctl bootstatus {SHUT_DOWN} -b"),
        ])
    );
}

#[test]
fn boot_accepts_a_simulator_that_is_already_booted() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(&format!("simctl boot {BOOTED}"), fails(ALREADY_BOOTED))
        .build();

    simctl(&xcrun).boot(BOOTED, GENEROUS).unwrap();

    assert_eq!(
        xcrun.calls(),
        lines(&[
            &format!("simctl boot {BOOTED}"),
            &format!("simctl bootstatus {BOOTED} -b"),
        ])
    );
}

#[test]
fn boot_stops_at_any_other_failure() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(
            &format!("simctl boot {UNAVAILABLE}"),
            fails("Unable to boot device because it cannot be located on disk."),
        )
        .build();

    let error = simctl(&xcrun).boot(UNAVAILABLE, GENEROUS).unwrap_err();

    assert!(matches!(&error, DeviceError::Failed { .. }), "{error:?}");
    assert_eq!(
        xcrun.calls(),
        lines(&[&format!("simctl boot {UNAVAILABLE}")])
    );
}

#[test]
fn boot_reports_a_boot_status_that_fails() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(
            &format!("simctl bootstatus {SHUT_DOWN} -b"),
            fails("Unrecognized subcommand: bootstatus"),
        )
        .build();

    let error = simctl(&xcrun).boot(SHUT_DOWN, GENEROUS).unwrap_err();

    assert_eq!(
        error.to_string(),
        format!(
            "xcrun simctl bootstatus {SHUT_DOWN} -b failed: Unrecognized subcommand: bootstatus"
        )
    );
}

#[test]
fn boot_gives_up_when_the_boot_status_takes_too_long() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(&format!("simctl bootstatus {SHUT_DOWN} -b"), stalls(5))
        .build();
    let begun = Instant::now();

    let error = simctl(&xcrun)
        .boot(SHUT_DOWN, Duration::from_secs(1))
        .unwrap_err();

    assert!(matches!(&error, DeviceError::TimedOut(_)), "{error:?}");
    assert_eq!(
        error.to_string(),
        format!("xcrun simctl bootstatus {SHUT_DOWN} -b did not answer in time")
    );
    assert!(begun.elapsed() < Duration::from_secs(4));
}

#[test]
fn shut_down_is_fine_with_a_simulator_that_is_already_off() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(
            &format!("simctl shutdown {SHUT_DOWN}"),
            fails(ALREADY_SHUT_DOWN),
        )
        .on(
            &format!("simctl shutdown {UNAVAILABLE}"),
            fails("Invalid device: 0A1B2C3D-3333"),
        )
        .build();
    let simctl = simctl(&xcrun);

    simctl.shut_down(BOOTED).unwrap();
    simctl.shut_down(SHUT_DOWN).unwrap();
    let error = simctl.shut_down(UNAVAILABLE).unwrap_err();

    assert!(matches!(&error, DeviceError::Failed { .. }), "{error:?}");
    assert_eq!(
        xcrun.calls(),
        lines(&[
            &format!("simctl shutdown {BOOTED}"),
            &format!("simctl shutdown {SHUT_DOWN}"),
            &format!("simctl shutdown {UNAVAILABLE}"),
        ])
    );
}

#[test]
fn attach_takes_a_listed_simulator_only() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let simctl = simctl(&xcrun);

    let device = simctl.attach(&BOOTED.to_lowercase()).unwrap();
    let unavailable = simctl.attach(UNAVAILABLE).unwrap_err();
    let stranger = simctl.attach("booted").unwrap_err();

    assert_eq!(device.platform(), "ios");
    assert_eq!(device.label(), BOOTED);
    assert_eq!(
        unavailable.to_string(),
        format!("there is no simulator {UNAVAILABLE}")
    );
    assert!(matches!(&stranger, DeviceError::Refused(_)), "{stranger:?}");
    assert_eq!(xcrun.calls(), lines(&[LIST, LIST, LIST]));
}

#[test]
fn axe_is_optional() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage.fake("axe").build();
    let with_axe = Simctl::with(xcrun.program().with(&["simctl"]), Some(axe.program()));

    assert!(with_axe.has_axe());
    assert!(!simctl(&xcrun).has_axe());
}

#[test]
fn locate_finds_xcrun_or_says_how_to_install_it() {
    match Simctl::locate() {
        Ok(_) => {}
        Err(error) => {
            assert!(error.is_missing_tool());
            assert_eq!(
                error.to_string(),
                "xcrun is not installed. Install it with: xcode-select --install"
            );
        }
    }
}
