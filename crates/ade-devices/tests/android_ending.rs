#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::process::Command;
use std::time::Duration;

use ade_devices::DeviceError;
use ade_devices::android::Sdk;
use support::emulator::until;
use support::{Fake, Stage, says, stalls};

const AVD: &str = "Pixel_Test_API35";
const NOBODY: &str = "List of devices attached\n\n";
const RUNNING: &str = "List of devices attached\nemulator-5554\tdevice\n\n";
const SERIAL: &str = "emulator-5554";
const KILL: &str = "-s emulator-5554 emu kill";
const GENEROUS: Duration = Duration::from_secs(20);

struct Booted {
    sdk: Sdk,
    adb: Fake,
    emulator: Fake,
    _stage: Stage,
}

fn booted() -> Booted {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns("devices", &[says(NOBODY), says(RUNNING)])
        .on(
            "-s emulator-5554 emu avd name",
            says("Pixel_Test_API35\nOK\n"),
        )
        .on(
            "-s emulator-5554 shell getprop sys.boot_completed",
            says("1\n"),
        )
        .on(KILL, says("OK: killing emulator, bye bye\n"))
        .build();
    let emulator = stage
        .fake("emulator")
        .on("-list-avds", says("Pixel_Test_API35\n"))
        .starting("-avd Pixel_Test_API35", stalls(30))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));
    assert_eq!(sdk.boot(AVD, GENEROUS).unwrap(), SERIAL);
    assert_eq!(emulator.calls_once_there_are(2).len(), 2);
    Booted {
        sdk,
        adb,
        emulator,
        _stage: stage,
    }
}

impl Booted {
    fn command(&self) -> String {
        format!("{} -avd", self.emulator.program().path().display())
    }

    fn runs(&self) -> bool {
        Command::new("pgrep")
            .args(["-f", &self.command()])
            .output()
            .is_ok_and(|found| found.status.success())
    }

    fn dies(&self) {
        let killed = Command::new("pkill")
            .args(["-KILL", "-f", &self.command()])
            .status();
        assert!(killed.unwrap().success());
        until("the end of the emulator", || !self.runs());
        std::thread::sleep(Duration::from_millis(100));
    }

    fn kills(&self) -> usize {
        self.adb.calls().iter().filter(|call| *call == KILL).count()
    }
}

#[test]
fn an_emulator_that_took_the_serial_of_ours_is_left_running() {
    let ours = booted();
    ours.dies();

    ours.sdk.shut_down(SERIAL).unwrap();
    let error = ours.sdk.shut_down(SERIAL).unwrap_err();

    assert!(matches!(&error, DeviceError::Refused(_)), "{error:?}");
    assert_eq!(ours.kills(), 0, "{:?}", ours.adb.calls());
}

#[test]
fn quitting_leaves_an_emulator_that_took_the_serial_of_ours() {
    let ours = booted();
    ours.dies();

    ours.sdk.shut_down_unwaited(SERIAL).unwrap();
    let _ = ours.sdk.shut_down(SERIAL);
    std::thread::sleep(Duration::from_millis(300));

    assert_eq!(ours.kills(), 0, "{:?}", ours.adb.calls());
}

#[test]
fn quitting_ends_the_emulator_usta_started() {
    let ours = booted();

    ours.sdk.shut_down_unwaited(SERIAL).unwrap();

    until("the kill", || ours.kills() == 1);
    ours.dies();
}

#[test]
fn an_emulator_somebody_else_started_is_never_shut_down() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on("devices", says(RUNNING))
        .on(
            "-s emulator-5554 emu avd name",
            says("Pixel_Test_API35\nOK\n"),
        )
        .on(KILL, says("OK\n"))
        .build();
    let emulator = stage
        .fake("emulator")
        .on("-list-avds", says("Pixel_Test_API35\n"))
        .build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    let serial = sdk.boot(AVD, GENEROUS).unwrap();

    assert!(!sdk.has_started(&serial));
    for refused in [sdk.shut_down(&serial), sdk.shut_down_unwaited(&serial)] {
        let error = refused.unwrap_err();
        assert_eq!(
            error.to_string(),
            "Usta did not start emulator-5554 and leaves it running"
        );
    }
    std::thread::sleep(Duration::from_millis(300));
    assert!(!adb.calls().iter().any(|call| call == KILL));
}
