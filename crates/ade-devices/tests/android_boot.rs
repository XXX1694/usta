#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::process::Command;
use std::time::{Duration, Instant};

use ade_devices::android::Sdk;
use ade_devices::{DeviceError, Loans};
use support::emulator::{Emulator, TOKEN, described_in, until};
use support::{Fake, Stage, fails, lines, says, stalls};

const AVD: &str = "Pixel_Test_API35";
const AVDS: &str = "Pixel_Test_API35\nTablet_Test_API34\n";
const START: &str = "-avd Pixel_Test_API35 -no-window -no-audio -no-boot-anim -no-snapshot-load \
    -no-snapshot-save -gpu host -grpc-use-token -idle-grpc-timeout 60 -grpc ";
const PHONE_AND_TABLET: &str = "List of devices attached\n\
    R58N12ABCDE\tdevice\n\
    emulator-5554\tdevice\n\
    \n";
const NEWCOMER_OFFLINE: &str = "List of devices attached\n\
    R58N12ABCDE\tdevice\n\
    emulator-5554\tdevice\n\
    emulator-5556\toffline\n\
    \n";
const NEWCOMER_ONLINE: &str = "List of devices attached\n\
    R58N12ABCDE\tdevice\n\
    emulator-5554\tdevice\n\
    emulator-5556\tdevice\n\
    \n";
const AVD_NAME: &str = "-s emulator-5554 emu avd name";
const NEWCOMER_NAME: &str = "-s emulator-5556 emu avd name";
const STRANGER_NAME: &str = "-s emulator-5558 emu avd name";
const BOOT_COMPLETED: &str = "-s emulator-5556 shell getprop sys.boot_completed";
const TWO_NEWCOMERS: &str = "List of devices attached\n\
    emulator-5558\tdevice\n\
    emulator-5556\tdevice\n\
    \n";
const GENEROUS: Duration = Duration::from_secs(20);

fn emulator_listing_avds(stage: &Stage) -> support::Script {
    stage.fake("emulator").on("-list-avds", says(AVDS))
}

fn still_runs(emulator: &Fake) -> bool {
    let started = format!("{} -avd", emulator.program().path().display());
    Command::new("pgrep")
        .args(["-f", &started])
        .status()
        .is_ok_and(|found| found.success())
}

fn started_with_a_port_of_its_own(emulator: &Fake) {
    let calls = emulator.calls_once_there_are(2);
    let [listed, started] = &calls[..] else {
        panic!("{calls:?}");
    };
    assert_eq!(listed, "-list-avds");
    let port = started.strip_prefix(START).unwrap();
    assert!(port.parse::<u16>().unwrap() > 1023, "{port}");
}

fn never_touches_the_phone(adb: &Fake) {
    let calls = adb.calls();
    assert!(
        calls.iter().all(|call| !call.contains("R58N12ABCDE")),
        "{calls:?}"
    );
}

#[test]
fn boot_returns_the_emulator_that_already_runs_the_avd() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on("devices", says(PHONE_AND_TABLET))
        .on(AVD_NAME, says("Pixel_Test_API35\r\nOK\r\n"))
        .build();
    let emulator = emulator_listing_avds(&stage).build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    let serial = sdk.boot(AVD, GENEROUS).unwrap();

    assert_eq!(serial, "emulator-5554");
    assert_eq!(adb.calls(), lines(&["devices", AVD_NAME]));
    assert_eq!(emulator.calls(), lines(&["-list-avds"]));
}

#[test]
fn boot_starts_the_emulator_and_waits_until_android_has_booted() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(
            "devices",
            &[
                says(PHONE_AND_TABLET),
                says(NEWCOMER_OFFLINE),
                says(NEWCOMER_ONLINE),
            ],
        )
        .on(AVD_NAME, says("Tablet_Test_API34\nOK\n"))
        .in_turns(
            NEWCOMER_NAME,
            &[fails("adb: device offline"), says("Pixel_Test_API35\nOK\n")],
        )
        .in_turns(BOOT_COMPLETED, &[says("\n"), says("1\n")])
        .build();
    let emulator = emulator_listing_avds(&stage).build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    let serial = sdk.boot(AVD, GENEROUS).unwrap();

    assert_eq!(serial, "emulator-5556");
    assert_eq!(
        adb.calls(),
        lines(&[
            "devices",
            AVD_NAME,
            "devices",
            NEWCOMER_NAME,
            "devices",
            NEWCOMER_NAME,
            BOOT_COMPLETED,
            "devices",
            NEWCOMER_NAME,
            BOOT_COMPLETED,
        ])
    );
    started_with_a_port_of_its_own(&emulator);
    never_touches_the_phone(&adb);
}

#[test]
fn boot_gives_up_when_the_patience_runs_out() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns("devices", &[says(PHONE_AND_TABLET), says(NEWCOMER_ONLINE)])
        .on(AVD_NAME, says("Tablet_Test_API34\nOK\n"))
        .on(NEWCOMER_NAME, says("Pixel_Test_API35\nOK\n"))
        .on(BOOT_COMPLETED, says("0\n"))
        .build();
    let emulator = emulator_listing_avds(&stage)
        .starting(START, stalls(5))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));
    let begun = Instant::now();

    let error = sdk.boot(AVD, Duration::from_millis(300)).unwrap_err();

    assert!(matches!(&error, DeviceError::TimedOut(_)), "{error:?}");
    let gone_by = Instant::now() + Duration::from_secs(2);
    while still_runs(&emulator) {
        assert!(Instant::now() < gone_by, "the emulator was left running");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        error.to_string(),
        "the emulator Pixel_Test_API35 did not answer in time"
    );
    assert!(begun.elapsed() < GENEROUS);
    started_with_a_port_of_its_own(&emulator);
    never_touches_the_phone(&adb);
}

#[test]
fn boot_takes_only_the_newcomer_that_runs_its_own_avd() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(
            "devices",
            &[says("List of devices attached\n\n"), says(TWO_NEWCOMERS)],
        )
        .on(STRANGER_NAME, says("Tablet_Test_API34\nOK\n"))
        .on(NEWCOMER_NAME, says("Pixel_Test_API35\nOK\n"))
        .on(BOOT_COMPLETED, says("1\n"))
        .on(
            "-s emulator-5558 shell getprop sys.boot_completed",
            says("1\n"),
        )
        .build();
    let emulator = emulator_listing_avds(&stage)
        .starting(START, stalls(5))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    let serial = sdk.boot(AVD, GENEROUS).unwrap();

    assert_eq!(serial, "emulator-5556");
    let calls = adb.calls();
    assert!(
        !calls
            .iter()
            .any(|call| call.starts_with("-s emulator-5558 shell")),
        "{calls:?}"
    );
}

#[test]
fn an_emulator_may_take_the_serial_of_one_that_just_left() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns("devices", &[says(NEWCOMER_OFFLINE), says(NEWCOMER_ONLINE)])
        .on(AVD_NAME, says("Tablet_Test_API34\nOK\n"))
        .in_turns(
            NEWCOMER_NAME,
            &[
                fails("error: could not connect to TCP port 5556"),
                says("Pixel_Test_API35\nOK\n"),
            ],
        )
        .on(BOOT_COMPLETED, says("1\n"))
        .build();
    let emulator = emulator_listing_avds(&stage)
        .starting(START, stalls(5))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    assert_eq!(sdk.boot(AVD, GENEROUS).unwrap(), "emulator-5556");
}

#[test]
fn a_boot_under_way_is_ended_when_the_loans_are_called_in() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on("devices", says("List of devices attached\n\n"))
        .build();
    let emulator = emulator_listing_avds(&stage)
        .starting(START, stalls(30))
        .build();
    let loans = Loans::default();
    let sdk = Sdk::with(adb.program(), Some(emulator.program())).lending(loans.clone());
    let booting = std::thread::spawn(move || sdk.boot(AVD, GENEROUS));
    let appeared_by = Instant::now() + Duration::from_secs(10);
    while loans.outstanding() == 0 || !still_runs(&emulator) {
        assert!(Instant::now() < appeared_by, "the emulator never started");
        std::thread::sleep(Duration::from_millis(20));
    }

    loans.call_in();

    let error = booting.join().unwrap().unwrap_err();
    assert!(matches!(&error, DeviceError::Failed { .. }), "{error:?}");
    assert!(!still_runs(&emulator));
    assert_eq!(loans.outstanding(), 0);
}

#[test]
fn boot_reports_an_emulator_that_stops_before_the_device_appears() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on("devices", says(PHONE_AND_TABLET))
        .on(AVD_NAME, says("Tablet_Test_API34\nOK\n"))
        .build();
    let emulator = emulator_listing_avds(&stage)
        .starting(START, fails("PANIC: Broken AVD system path"))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    let error = sdk.boot(AVD, GENEROUS).unwrap_err();

    assert!(matches!(&error, DeviceError::Failed { .. }), "{error:?}");
    assert!(
        error.to_string().starts_with(
            "emulator -avd Pixel_Test_API35 failed: it stopped before the device appeared"
        ),
        "{error}"
    );
}

#[test]
fn boot_refuses_an_avd_the_emulator_does_not_list() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on("devices", says(PHONE_AND_TABLET))
        .build();
    let emulator = emulator_listing_avds(&stage).build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    let error = sdk
        .boot("Pixel_Test_API35 -wipe-data", GENEROUS)
        .unwrap_err();

    assert!(matches!(&error, DeviceError::Refused(_)), "{error:?}");
    assert_eq!(
        error.to_string(),
        "there is no Android virtual device named Pixel_Test_API35 -wipe-data"
    );
    assert_eq!(emulator.calls(), lines(&["-list-avds"]));
    assert!(adb.calls().is_empty());
}

#[test]
fn boot_names_the_missing_emulator() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on("devices", says(PHONE_AND_TABLET))
        .build();
    let sdk = Sdk::with(adb.program(), None);

    let error = sdk.boot(AVD, GENEROUS).unwrap_err();

    assert!(error.is_missing_tool());
    assert!(error.to_string().starts_with("emulator is not installed."));
    assert!(adb.calls().is_empty());
}

#[test]
fn an_emulator_that_refuses_to_shut_down_is_ended_by_force() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(
            "devices",
            &[says("List of devices attached\n\n"), says(NEWCOMER_ONLINE)],
        )
        .on(AVD_NAME, says("Tablet_Test_API34\nOK\n"))
        .on(NEWCOMER_NAME, says("Pixel_Test_API35\nOK\n"))
        .on(BOOT_COMPLETED, says("1\n"))
        .on(
            "-s emulator-5556 emu kill",
            fails("error: could not connect"),
        )
        .build();
    let emulator = emulator_listing_avds(&stage)
        .starting(START, stalls(30))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));
    let serial = sdk.boot(AVD, GENEROUS).unwrap();
    assert_eq!(emulator.calls_once_there_are(2).len(), 2);
    assert!(still_runs(&emulator));

    sdk.clone().shut_down(&serial).unwrap();

    let gone_by = Instant::now() + Duration::from_secs(2);
    while still_runs(&emulator) {
        assert!(Instant::now() < gone_by, "the emulator was left running");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(sdk.shut_down(&serial).is_err());
}

#[test]
fn the_heart_beats_until_the_emulator_is_shut_down() {
    let emulator_behind = Emulator::start();
    let registry = tempfile::tempdir().unwrap();
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(
            "devices",
            &[says("List of devices attached\n\n"), says(NEWCOMER_ONLINE)],
        )
        .on(AVD_NAME, says("Tablet_Test_API34\nOK\n"))
        .on(NEWCOMER_NAME, says("Pixel_Test_API35\nOK\n"))
        .on(BOOT_COMPLETED, says("1\n"))
        .on(
            "-s emulator-5556 emu kill",
            fails("error: could not connect"),
        )
        .build();
    let emulator = emulator_listing_avds(&stage)
        .starting(START, stalls(30))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program())).registered_in(registry.path());
    let serial = sdk.boot(AVD, GENEROUS).unwrap();
    let started = format!("{} -avd", emulator.program().path().display());
    let found = Command::new("pgrep").args(["-o", "-f", &started]).output();
    let leader = String::from_utf8(found.unwrap().stdout).unwrap();
    let beats = || emulator_behind.notes(|notes| notes.calls.clone());
    assert!(beats().is_empty());

    let port = emulator_behind.port;
    described_in(registry.path(), leader.trim().parse().unwrap(), port, TOKEN);

    until("a heartbeat", || beats() == ["getStatus"]);
    assert_eq!(emulator_behind.notes(|notes| notes.connected), 1);
    sdk.shut_down(&serial).unwrap();
    until("the last beat", || {
        emulator_behind.notes(|notes| notes.connected) == 0
    });
}
