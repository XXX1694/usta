#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use ade_devices::ios::{IosDevice, Simctl};
use ade_devices::{Device, DeviceError, FrameFormat};
use support::{Fake, PNG, Script, Stage, fails, lines, mutters, prints, says};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const LIST: &str = "simctl list devices --json";
const HELP: &str = "simctl help io";
const SHOT_TO_STDOUT: &str =
    "simctl io 0A1B2C3D-1111-4AAA-8BBB-000000000001 screenshot --type=png -";
const SHOT_TO_FILE: &str = "simctl io 0A1B2C3D-1111-4AAA-8BBB-000000000001 screenshot --type=png /";
const HELP_WITH_STDOUT: &str = "Set up a device IO operation.\n\
    Usage: simctl io <device> <operation> <arguments>\n\
    \n\
    \tscreenshot [--type=<type>] [--display=<display>] [--mask=<policy>] <file or url>\n\
    \t    Saves a screenshot as a PNG to the specified file or url(use \"-\" for stdout).\n\
    \t    --type       Can be \"png\", \"tiff\", \"bmp\", \"gif\", \"jpeg\". Default is png.\n";
const HELP_WITHOUT_STDOUT: &str = "Set up a device IO operation.\n\
    Usage: simctl io <device> <operation> <arguments>\n\
    \n\
    \tscreenshot [--type=<type>] <file or url>\n\
    \t    Saves a screenshot as a PNG to the specified file or url.\n";

fn xcrun(stage: &Stage) -> Script {
    stage.fake("xcrun").on(LIST, says(SIMULATORS))
}

fn attached(xcrun: &Fake) -> IosDevice {
    Simctl::with(xcrun.program().with(&["simctl"]), None)
        .attach(UDID)
        .unwrap()
}

fn calls_after_attaching(xcrun: &Fake) -> Vec<String> {
    let calls = xcrun.calls();
    assert_eq!(calls[0], LIST);
    calls[1..].to_vec()
}

#[test]
fn open_hands_an_address_to_openurl() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let mut device = attached(&xcrun);

    device
        .open("https://example.com/cart?item=7&coupon=x")
        .unwrap();
    device.open("shop://orders/42").unwrap();
    device.open("mailto:pat@example.com").unwrap();

    assert_eq!(
        calls_after_attaching(&xcrun),
        lines(&[
            &format!("simctl openurl {UDID} https://example.com/cart?item=7&coupon=x"),
            &format!("simctl openurl {UDID} shop://orders/42"),
            &format!("simctl openurl {UDID} mailto:pat@example.com"),
        ])
    );
}

#[test]
fn open_launches_a_bundle_identifier() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(
            &format!("simctl launch {UDID} com.example.shop"),
            says("com.example.shop: 4242\n"),
        )
        .build();
    let mut device = attached(&xcrun);

    device.open(" com.example.shop ").unwrap();

    assert_eq!(
        calls_after_attaching(&xcrun),
        lines(&[&format!("simctl launch {UDID} com.example.shop")])
    );
}

#[test]
fn open_refuses_what_is_neither_an_address_nor_a_bundle() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let mut device = attached(&xcrun);

    for target in [
        "",
        "Shop",
        "--console",
        "-x.y",
        "shop://a b",
        "com.example.shop --wait",
        ":x",
    ] {
        let error = device.open(target).unwrap_err();
        assert!(
            matches!(&error, DeviceError::Refused(_)),
            "{target}: {error:?}"
        );
    }
    assert!(calls_after_attaching(&xcrun).is_empty());
}

#[test]
fn open_reports_what_simctl_could_not_open() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(
            &format!("simctl launch {UDID} com.example.absent"),
            fails("The request to open \"com.example.absent\" failed."),
        )
        .build();
    let mut device = attached(&xcrun);

    let error = device.open("com.example.absent").unwrap_err();

    assert!(matches!(&error, DeviceError::Failed { .. }), "{error:?}");
}

#[test]
fn screenshot_reads_stdout_when_the_help_promises_it() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(HELP, mutters(HELP_WITH_STDOUT))
        .on(SHOT_TO_STDOUT, prints(PNG))
        .build();
    let mut device = attached(&xcrun);

    let first = device.screenshot().unwrap();
    let second = device.screenshot().unwrap();

    assert_eq!(first.format, FrameFormat::Png);
    assert_eq!(first.bytes, PNG);
    assert_eq!(second, first);
    assert_eq!(
        calls_after_attaching(&xcrun),
        lines(&[HELP, SHOT_TO_STDOUT, SHOT_TO_STDOUT])
    );
}

#[test]
fn screenshot_goes_through_a_file_when_the_help_does_not() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(HELP, mutters(HELP_WITHOUT_STDOUT))
        .saving(SHOT_TO_FILE, PNG)
        .build();
    let mut device = attached(&xcrun);

    let frame = device.screenshot().unwrap();

    let calls = calls_after_attaching(&xcrun);
    let saved_to = calls[1].strip_prefix(SHOT_TO_FILE).unwrap();
    let saved_to = Path::new("/").join(saved_to);
    assert_eq!(frame.bytes, PNG);
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], HELP);
    assert!(saved_to.is_absolute());
    assert_eq!(saved_to.extension().unwrap(), "png");
    assert!(!saved_to.exists());
}

#[test]
fn screenshot_falls_back_to_a_file_when_stdout_is_not_a_png() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(HELP, says(HELP_WITH_STDOUT))
        .on(SHOT_TO_STDOUT, says("Wrote screenshot to: -\n"))
        .saving(SHOT_TO_FILE, PNG)
        .build();
    let mut device = attached(&xcrun);

    let first = device.screenshot().unwrap();
    let second = device.screenshot().unwrap();

    let calls = calls_after_attaching(&xcrun);
    assert_eq!(first.bytes, PNG);
    assert_eq!(second.bytes, PNG);
    assert_eq!(calls.len(), 4);
    assert_eq!(&calls[..2], lines(&[HELP, SHOT_TO_STDOUT]));
    assert!(calls[2].starts_with(SHOT_TO_FILE) && calls[3].starts_with(SHOT_TO_FILE));
    assert_ne!(calls[2], calls[3]);
}

#[test]
fn screenshot_reports_a_simulator_that_cannot_be_captured() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(HELP, mutters(HELP_WITH_STDOUT))
        .on(
            SHOT_TO_STDOUT,
            fails("Unable to capture: device is not booted"),
        )
        .build();
    let mut device = attached(&xcrun);

    let error = device.screenshot().unwrap_err();

    assert!(matches!(&error, DeviceError::Failed { .. }), "{error:?}");
    let calls = calls_after_attaching(&xcrun);
    assert_eq!(&calls[..2], lines(&[HELP, SHOT_TO_STDOUT]));
    assert_eq!(calls.len(), 3);
    assert!(calls[2].starts_with(SHOT_TO_FILE));
}

#[test]
fn screenshot_moves_to_a_file_when_simctl_cannot_write_to_stdout() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(HELP, says(HELP_WITH_STDOUT))
        .on(
            SHOT_TO_STDOUT,
            fails("You can't save the file \"-\" because the volume is read only."),
        )
        .saving(SHOT_TO_FILE, PNG)
        .build();
    let mut device = attached(&xcrun);

    let first = device.screenshot().unwrap();
    let second = device.screenshot().unwrap();

    let calls = calls_after_attaching(&xcrun);
    assert_eq!(first.bytes, PNG);
    assert_eq!(second.bytes, PNG);
    assert_eq!(&calls[..2], lines(&[HELP, SHOT_TO_STDOUT]));
    assert_eq!(calls.len(), 4);
    assert!(calls[2].starts_with(SHOT_TO_FILE) && calls[3].starts_with(SHOT_TO_FILE));
}

#[test]
fn screenshot_rejects_a_saved_file_that_is_not_a_png() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(HELP, mutters(HELP_WITHOUT_STDOUT))
        .saving(SHOT_TO_FILE, b"not a picture")
        .build();
    let mut device = attached(&xcrun);

    let error = device.screenshot().unwrap_err();

    assert!(matches!(&error, DeviceError::Parse(_)), "{error:?}");
}

#[test]
fn stop_leaves_the_simulator_alone() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let mut device = attached(&xcrun);

    device.stop().unwrap();

    assert!(calls_after_attaching(&xcrun).is_empty());
}

#[test]
fn a_file_address_is_never_opened_in_the_simulator() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let mut device = attached(&xcrun);

    for address in ["file:///Users/tester/.ssh/id_ed25519", " FILE:/etc/hosts"] {
        let error = device.open(address).unwrap_err();
        assert!(matches!(&error, DeviceError::Refused(_)), "{error:?}");
        assert!(error.to_string().contains("this Mac's files"), "{error}");
    }
    assert_eq!(xcrun.calls(), lines(&[LIST]));
}
