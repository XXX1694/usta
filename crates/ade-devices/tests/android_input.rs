#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::{Device, DeviceError, Key};
use support::{Fake, Stage, fails, lines, says};

const LOGIN: &str = include_str!("fixtures/login_dump.xml");
const DUMP: &str = "-s emulator-5554 exec-out uiautomator dump /dev/tty";

fn attached(adb: &Fake) -> AndroidDevice {
    Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap()
}

const TYPING: &str = "-s emulator-5554 shell sh";

fn typing(text: &str) -> String {
    let stage = Stage::open();
    let adb = stage.fake("adb").hearing(TYPING, says("")).build();
    attached(&adb).type_text(text, None).unwrap();
    assert_eq!(adb.calls(), lines(&[TYPING]));
    adb.heard()
}

#[test]
fn typed_spaces_become_percent_s_inside_single_quotes() {
    assert_eq!(
        typing("hello big world"),
        "input text 'hello%sbig%sworld'\n"
    );
}

#[test]
fn typed_shell_characters_stay_inside_the_quotes() {
    assert_eq!(
        typing(r#"it's "a" $HOME; `id` & (x) > y \ *"#),
        "input text 'it'\\''s%s\"a\"%s$HOME;%s`id`%s&%s(x)%s>%sy%s\\%s*'\n"
    );
}

#[test]
fn a_literal_percent_s_is_typed_in_two_goes() {
    assert_eq!(
        typing("100%sure thing"),
        "input text '100%' && input text 'sure%sthing'\n"
    );
}

#[test]
fn a_failed_typing_does_not_say_what_was_typed() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(TYPING, fails("sh: 'hunter2': inaccessible or not found"))
        .build();

    let error = attached(&adb).type_text("hunter2", None).unwrap_err();

    assert_eq!(
        error.to_string(),
        "adb -s emulator-5554 shell sh failed: the text could not be typed"
    );
}

#[test]
fn typing_nothing_calls_nothing() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    attached(&adb).type_text("", None).unwrap();
    assert!(adb.calls().is_empty());
}

#[test]
fn type_text_taps_the_field_first() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(DUMP, says(LOGIN))
        .hearing(TYPING, says(""))
        .build();
    let mut device = attached(&adb);
    device.tree().unwrap();

    device.type_text("pat@example.com", Some("e7")).unwrap();

    assert_eq!(
        adb.calls(),
        lines(&[DUMP, "-s emulator-5554 shell input tap 540 706", TYPING,])
    );
    assert_eq!(adb.heard(), "input text 'pat@example.com'\n");
}

#[test]
fn type_text_does_not_type_when_the_field_is_unknown() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = attached(&adb);

    let error = device.type_text("hello", Some("e7")).unwrap_err();

    assert!(matches!(&error, DeviceError::NoSuchElement(reference) if reference == "e7"));
    assert!(adb.calls().is_empty());
}

#[test]
fn type_text_refuses_what_adb_cannot_type() {
    let stage = Stage::open();
    let adb = stage.fake("adb").on(DUMP, says(LOGIN)).build();
    let mut device = attached(&adb);
    device.tree().unwrap();

    for text in ["привет", "naïve", "ok 👍"] {
        let error = device.type_text(text, Some("e7")).unwrap_err();
        assert!(matches!(&error, DeviceError::Refused(_)), "{error:?}");
        assert_eq!(error.to_string(), "adb can type ASCII text only");
    }
    assert_eq!(adb.calls(), lines(&[DUMP]));
}

#[test]
fn every_key_has_its_android_keycode() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = attached(&adb);
    let codes = [
        (Key::Enter, 66),
        (Key::Tab, 61),
        (Key::Escape, 111),
        (Key::Backspace, 67),
        (Key::Back, 4),
        (Key::Home, 3),
    ];

    for (key, _) in codes {
        device.key(key).unwrap();
    }

    let expected: Vec<String> = codes
        .iter()
        .map(|(_, code)| format!("-s emulator-5554 shell input keyevent {code}"))
        .collect();
    assert_eq!(adb.calls(), expected);
    assert_eq!(codes.len(), Key::ALL.len());
}

#[test]
fn swipe_takes_three_hundred_milliseconds() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = attached(&adb);

    device.swipe((540, 1800), (540, 600)).unwrap();

    assert_eq!(
        adb.calls(),
        lines(&["-s emulator-5554 shell input swipe 540 1800 540 600 300"])
    );
}

#[test]
fn a_failing_input_command_is_reported() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(
            "-s emulator-5554 shell input keyevent 4",
            fails("adb: device 'emulator-5554' not found"),
        )
        .build();
    let mut device = attached(&adb);

    let error = device.key(Key::Back).unwrap_err();

    assert_eq!(
        error.to_string(),
        "adb -s emulator-5554 shell input failed: adb: device 'emulator-5554' not found"
    );
}
