#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::{Device, DeviceError, FrameFormat, Target};
use support::{Fake, PNG, Script, Stage, fails, lines, prints, says};

const LOGIN: &str = include_str!("fixtures/login_dump.xml");
const DUMP: &str = "-s emulator-5554 exec-out uiautomator dump /dev/tty";
const SCREENCAP: &str = "-s emulator-5554 exec-out screencap -p";
const OPEN_ADDRESS: &str = "-s emulator-5554 shell am start -a android.intent.action.VIEW -d 'https://example.com/cart?item=7&coupon=it'\\''s'";
const OPEN_ACTIVITY: &str = "-s emulator-5554 shell am start -n com.example.shop/.LoginActivity";
const OPEN_PACKAGE: &str =
    "-s emulator-5554 shell monkey -p com.example.shop -c android.intent.category.LAUNCHER 1";
const IS_INSTALLED: &str = "-s emulator-5554 shell pm path com.example.shop";
const INSTALLED: &str = "package:/data/app/~~Zk3==/com.example.shop-9a==/base.apk\n";

fn attached(adb: &Fake) -> AndroidDevice {
    Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap()
}

fn showing_the_login_screen(stage: &Stage) -> Script {
    let printed = format!("{LOGIN}UI hierchary dumped to: /dev/tty\n");
    stage.fake("adb").on(DUMP, says(&printed))
}

#[test]
fn an_emulator_is_known_by_its_avd_and_asked_until_it_has_said_it() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(
            "-s emulator-5554 emu avd name",
            &[fails("no answer"), says("Work_API35\r\nOK\r\n")],
        )
        .build();
    let device = Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap();
    let named = [(); 3].map(|()| device.lasting_name());
    assert_eq!(
        named.each_ref().map(Option::as_deref),
        [None, Some("Work_API35"), Some("Work_API35")]
    );
    assert_eq!(device.label(), "emulator-5554");
    assert_eq!(adb.calls().len(), 2);
}

#[test]
fn open_views_an_address_quoted_for_the_device_shell() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = attached(&adb);

    device
        .open("https://example.com/cart?item=7&coupon=it's")
        .unwrap();

    assert_eq!(adb.calls(), lines(&[OPEN_ADDRESS]));
}

#[test]
fn open_starts_an_activity_or_launches_a_package() {
    let stage = Stage::open();
    let adb = stage.fake("adb").on(IS_INSTALLED, says(INSTALLED)).build();
    let mut device = attached(&adb);

    device.open("com.example.shop/.LoginActivity").unwrap();
    device.open("com.example.shop").unwrap();
    device.open("com.example.shop/.Outer$Inner").unwrap();

    assert_eq!(
        adb.calls(),
        lines(&[
            OPEN_ACTIVITY,
            IS_INSTALLED,
            OPEN_PACKAGE,
            "-s emulator-5554 shell am start -n 'com.example.shop/.Outer$Inner'",
        ])
    );
}

#[test]
fn open_refuses_what_is_neither_an_address_nor_an_app() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = attached(&adb);
    let targets = [
        "",
        "shop",
        "https://",
        "file:///sdcard/secrets.txt",
        "com.example.shop; reboot",
        "com.example.shop/.Login;reboot",
        "com..shop",
        "https://example.com/a b",
    ];

    for target in targets {
        let error = device.open(target).unwrap_err();
        assert!(
            matches!(&error, DeviceError::Refused(_)),
            "{target}: {error:?}"
        );
    }
    assert!(adb.calls().is_empty());
}

#[test]
fn open_reports_what_android_could_not_start() {
    let stage = Stage::open();
    let missing_activity = "Starting: Intent { cmp=com.example.shop/.Nowhere }\n\
        Error type 3\n\
        Error: Activity class {com.example.shop/com.example.shop.Nowhere} does not exist.\n";
    let adb = stage
        .fake("adb")
        .on(
            "-s emulator-5554 shell am start -n com.example.shop/.Nowhere",
            says(missing_activity),
        )
        .on(IS_INSTALLED, says(INSTALLED))
        .on(
            OPEN_PACKAGE,
            says("  bash arg: -p\n** No activities found to run, monkey aborted.\n"),
        )
        .on(
            "-s emulator-5554 shell pm path com.example.absent",
            fails(""),
        )
        .on(
            "-s emulator-5554 shell pm path com.example.offline",
            fails("adb: device offline"),
        )
        .build();
    let mut device = attached(&adb);

    let activity = device.open("com.example.shop/.Nowhere").unwrap_err();
    let package = device.open("com.example.shop").unwrap_err();
    let absent = device.open("com.example.absent").unwrap_err();
    let offline = device.open("com.example.offline").unwrap_err();

    assert_eq!(
        activity.to_string(),
        "am start failed: Error type 3 / Error: Activity class {com.example.shop/com.example.shop.Nowhere} does not exist."
    );
    assert_eq!(
        package.to_string(),
        "monkey failed: No activities found to run, monkey aborted."
    );
    assert_eq!(
        absent.to_string(),
        "no app with the package com.example.absent is installed on this emulator"
    );
    assert!(offline.to_string().ends_with("device offline"), "{offline}");
    assert!(
        !adb.calls()
            .iter()
            .any(|call| call.contains("monkey -p com.example.absent"))
    );
}

#[test]
fn tree_returns_the_compacted_dump() {
    let stage = Stage::open();
    let adb = showing_the_login_screen(&stage).build();
    let mut device = attached(&adb);

    let tree = device.tree().unwrap();

    assert_eq!(tree.role, "screen");
    assert_eq!(tree.children.len(), 14);
    assert!(tree.find("e1").is_none());
    assert_eq!(tree.find("e13").unwrap().name, "Sign in");
    assert!(tree.outline().contains("  - button \"Sign in\" [e13]\n"));
    assert_eq!(adb.calls(), lines(&[DUMP]));
}

#[test]
fn tree_ignores_what_is_printed_around_the_hierarchy() {
    let stage = Stage::open();
    let printed =
        format!("WARNING: linker: unused DT entry\n{LOGIN}\nUI hierchary dumped to: /dev/tty\n");
    let adb = stage.fake("adb").on(DUMP, says(&printed)).build();
    let mut device = attached(&adb);

    let tree = device.tree().unwrap();

    assert_eq!(tree.count(), 18);
}

#[test]
fn tree_reports_a_dump_that_did_not_happen() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(DUMP, says("ERROR: could not get idle state.\n"))
        .build();
    let mut device = attached(&adb);

    let error = device.tree().unwrap_err();

    assert_eq!(
        error.to_string(),
        "uiautomator dump failed: ERROR: could not get idle state."
    );
}

#[test]
fn tap_by_reference_hits_the_centre_of_the_bounds() {
    let stage = Stage::open();
    let adb = showing_the_login_screen(&stage).build();
    let mut device = attached(&adb);
    device.tree().unwrap();

    device.tap(&Target::Element("e13".to_owned())).unwrap();
    device.tap(&Target::Element("e1".to_owned())).unwrap();

    assert_eq!(
        adb.calls(),
        lines(&[
            DUMP,
            "-s emulator-5554 shell input tap 540 1166",
            "-s emulator-5554 shell input tap 540 1200",
        ])
    );
}

#[test]
fn tap_at_a_point_needs_no_snapshot() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = attached(&adb);

    device.tap(&Target::Point { x: 12, y: 345 }).unwrap();

    assert_eq!(
        adb.calls(),
        lines(&["-s emulator-5554 shell input tap 12 345"])
    );
}

#[test]
fn tap_needs_a_known_element_that_is_on_the_screen() {
    let stage = Stage::open();
    let adb = showing_the_login_screen(&stage).build();
    let mut device = attached(&adb);

    let before_any_snapshot = device.tap(&Target::Element("e13".to_owned())).unwrap_err();
    device.tree().unwrap();
    let unknown = device.tap(&Target::Element("e99".to_owned())).unwrap_err();
    let unnamed = device.tap(&Target::Element(String::new())).unwrap_err();
    let hidden = device.tap(&Target::Element("e22".to_owned())).unwrap_err();

    assert!(
        matches!(&before_any_snapshot, DeviceError::NoSuchElement(reference) if reference == "e13")
    );
    assert!(matches!(&unknown, DeviceError::NoSuchElement(reference) if reference == "e99"));
    assert!(matches!(&unnamed, DeviceError::NoSuchElement(_)));
    assert!(matches!(&hidden, DeviceError::NotOnScreen(reference) if reference == "e22"));
    assert_eq!(adb.calls(), lines(&[DUMP]));
}

#[test]
fn screenshot_passes_the_png_bytes_through() {
    let stage = Stage::open();
    let adb = stage.fake("adb").on(SCREENCAP, prints(PNG)).build();
    let mut device = attached(&adb);

    let frame = device.screenshot().unwrap();

    assert_eq!(frame.format, FrameFormat::Png);
    assert_eq!(frame.bytes, PNG);
    assert_eq!(adb.calls(), lines(&[SCREENCAP]));
}

#[test]
fn screenshot_rejects_what_is_not_a_png() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .in_turns(
            SCREENCAP,
            &[says("screencap: not found\n"), fails("adb: device offline")],
        )
        .build();
    let mut device = attached(&adb);

    let not_a_picture = device.screenshot().unwrap_err();
    let offline = device.screenshot().unwrap_err();

    assert!(
        matches!(&not_a_picture, DeviceError::Parse(_)),
        "{not_a_picture:?}"
    );
    assert!(
        matches!(&offline, DeviceError::Failed { .. }),
        "{offline:?}"
    );
}

fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec();
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes
}

#[test]
fn touches_follow_the_picture_when_the_screen_is_rotated() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(
            "-s emulator-5554 shell wm size",
            says("Physical size: 1080x2400\n"),
        )
        .in_turns(
            SCREENCAP,
            &[prints(&picture(2400, 1080)), prints(&picture(1080, 2400))],
        )
        .build();
    let mut device = attached(&adb);

    assert_eq!(device.touch_size().unwrap(), (2400, 1080));
    device.screenshot().unwrap();
    assert_eq!(device.touch_size().unwrap(), (1080, 2400));
}
