#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::android::{Running, Sdk, is_emulator};
use ade_devices::{Device, DeviceError, Key};
use support::{Stage, fails, lines, says};

const PHONE: &str = "R58N12ABCDE";
const NETWORK_PHONE: &str = "192.168.1.20:5555";
const DEVICES: &str = "List of devices attached\n\
    R58N12ABCDE\tdevice\n\
    emulator-5554\tdevice\n\
    192.168.1.20:5555\tdevice\n\
    emulator-5556\toffline\n\
    \n";
const AVDS: &str = "INFO    | Storing crashdata in: /tmp/android-tester/emu-crash-34.2.14.db, detection is enabled for process: 4242\n\
    Pixel_Test_API35\n\
    WARNING | the emulator is out of date\n\
    Tablet-10.1_API_34\n\
    \n";

fn refusal(serial: &str) -> String {
    format!("Usta drives emulators only, {serial} is not one")
}

#[test]
fn only_the_emulator_form_counts_as_an_emulator() {
    for serial in ["emulator-5554", "emulator-1", "emulator-55555"] {
        assert!(is_emulator(serial), "{serial}");
    }
    let others = [
        "",
        "emulator-",
        "emulator-555555",
        "emulator-55a4",
        "emulator--5554",
        "emulator-5554 ",
        " emulator-5554",
        "Emulator-5554",
        "emulator-5554;reboot",
        "emulator-٥٥٥٤",
        PHONE,
        NETWORK_PHONE,
    ];
    for serial in others {
        assert!(!is_emulator(serial), "{serial}");
    }
}

#[test]
fn running_lists_emulators_and_leaves_phones_out() {
    let stage = Stage::open();
    let adb = stage.fake("adb").on("devices", says(DEVICES)).build();
    let sdk = Sdk::with(adb.program(), None);

    let running = sdk.running().unwrap();

    let expected = [("emulator-5554", "device"), ("emulator-5556", "offline")]
        .map(|(serial, state)| Running {
            serial: serial.to_owned(),
            state: state.to_owned(),
        })
        .to_vec();
    assert_eq!(running, expected);
    assert_eq!(adb.calls(), lines(&["devices"]));
}

#[test]
fn running_reports_what_adb_complained_about() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on("devices", fails("adb: no server\ncannot connect to daemon"))
        .build();
    let sdk = Sdk::with(adb.program(), None);

    let error = sdk.running().unwrap_err();

    assert_eq!(
        error.to_string(),
        "adb devices failed: adb: no server / cannot connect to daemon"
    );
}

#[test]
fn attach_refuses_a_phone_without_calling_adb() {
    let stage = Stage::open();
    let adb = stage.fake("adb").on("devices", says(DEVICES)).build();
    let sdk = Sdk::with(adb.program(), None);

    for serial in [PHONE, NETWORK_PHONE, "emulator-5554 -s R58N12ABCDE", ""] {
        let error = sdk.attach(serial).unwrap_err();
        assert!(matches!(&error, DeviceError::Refused(_)), "{error:?}");
        assert_eq!(error.to_string(), refusal(serial));
    }
    assert!(adb.calls().is_empty());
}

#[test]
fn attach_addresses_every_call_to_the_emulator() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let sdk = Sdk::with(adb.program(), None);

    let mut device = sdk.attach("emulator-5554").unwrap();
    device.key(Key::Home).unwrap();
    device.stop().unwrap();

    assert_eq!(device.platform(), "android");
    assert_eq!(device.label(), "emulator-5554");
    assert_eq!(
        adb.calls(),
        lines(&["-s emulator-5554 shell input keyevent 3"])
    );
}

#[test]
fn shut_down_kills_an_emulator_and_never_a_phone() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(
            "-s emulator-5554 emu kill",
            says("OK: killing emulator, bye bye\nOK\n"),
        )
        .build();
    let sdk = Sdk::with(adb.program(), None);

    sdk.shut_down("emulator-5554").unwrap();
    let error = sdk.shut_down(PHONE).unwrap_err();

    assert_eq!(error.to_string(), refusal(PHONE));
    assert_eq!(adb.calls(), lines(&["-s emulator-5554 emu kill"]));
}

#[test]
fn avds_keeps_plain_names_only() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let emulator = stage.fake("emulator").on("-list-avds", says(AVDS)).build();
    let sdk = Sdk::with(adb.program(), Some(emulator.program()));

    let avds = sdk.avds().unwrap();

    assert_eq!(avds, lines(&["Pixel_Test_API35", "Tablet-10.1_API_34"]));
    assert_eq!(emulator.calls(), lines(&["-list-avds"]));
    assert!(adb.calls().is_empty());
}

#[test]
fn avds_names_the_missing_emulator() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let sdk = Sdk::with(adb.program(), None);

    let error = sdk.avds().unwrap_err();

    assert!(error.is_missing_tool());
    assert_eq!(
        error.to_string(),
        "emulator is not installed. Install it with: install the Android Emulator from Android Studio's SDK Manager"
    );
}

#[test]
fn locate_in_takes_adb_and_the_emulator_from_the_sdk_folder() {
    let stage = Stage::open();
    let adb = stage
        .fake("sdk/platform-tools/adb")
        .on("devices", says(DEVICES))
        .build();
    let emulator = stage
        .fake("sdk/emulator/emulator")
        .on("-list-avds", says(AVDS))
        .build();
    let roots = [stage.path().join("no-sdk-here"), stage.path().join("sdk")];

    let sdk = Sdk::locate_in(&roots).unwrap();

    assert_eq!(sdk.running().unwrap().len(), 2);
    assert_eq!(sdk.avds().unwrap().len(), 2);
    assert_eq!(adb.calls(), lines(&["devices"]));
    assert_eq!(emulator.calls(), lines(&["-list-avds"]));
}

#[test]
fn locate_finds_adb_or_says_how_to_install_it() {
    match Sdk::locate() {
        Ok(_) => {}
        Err(error) => {
            assert!(error.is_missing_tool());
            assert_eq!(
                error.to_string(),
                "adb is not installed. Install it with: brew install --cask android-platform-tools"
            );
        }
    }
}
