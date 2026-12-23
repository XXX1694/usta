#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::ios::{IosDevice, Simctl};
use ade_devices::{Device, DeviceError, Key, Target};
use support::{Fake, Stage, fails, lines, says};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const SCREEN: &str = include_str!("fixtures/describe_ui.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const DESCRIBE: &str = "describe-ui --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const AXE_KEYS: [(Key, &str); 5] = [
    (Key::Enter, "key 40"),
    (Key::Tab, "key 43"),
    (Key::Escape, "key 41"),
    (Key::Backspace, "key 42"),
    (Key::Home, "button home"),
];

fn xcrun(stage: &Stage) -> Fake {
    stage
        .fake("xcrun")
        .on("simctl list devices --json", says(SIMULATORS))
        .build()
}

fn attached(xcrun: &Fake, axe: Option<&Fake>) -> IosDevice {
    let simctl = xcrun.program().with(&["simctl"]);
    Simctl::with(simctl, axe.map(Fake::program))
        .attach(UDID)
        .unwrap()
}

fn to_the_simulator(words: &str) -> String {
    format!("{words} --udid {UDID}")
}

fn is_missing_axe(error: &DeviceError) -> bool {
    error.is_missing_tool()
        && error.to_string()
            == "axe is not installed. Install it with: brew install cameroncooke/axe/axe"
}

#[test]
fn without_axe_every_accessibility_and_input_call_names_the_missing_tool() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let mut device = attached(&xcrun, None);
    let sign_in = Target::Element("e9".to_owned());

    let mut errors = vec![
        device.tree().unwrap_err(),
        device.tap(&Target::Point { x: 10, y: 20 }).unwrap_err(),
        device.tap(&sign_in).unwrap_err(),
        device.type_text("hello", None).unwrap_err(),
        device.type_text("hello", Some("e5")).unwrap_err(),
        device.type_text("", None).unwrap_err(),
        device.swipe((10, 600), (10, 200)).unwrap_err(),
    ];
    errors.extend(AXE_KEYS.map(|(key, _)| device.key(key).unwrap_err()));

    assert_eq!(errors.len(), 12);
    for error in &errors {
        assert!(is_missing_axe(error), "{error:?}");
    }
    assert_eq!(xcrun.calls(), lines(&["simctl list devices --json"]));
}

#[test]
fn back_is_unsupported_with_or_without_axe() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage.fake("axe").build();

    let without = attached(&xcrun, None).key(Key::Back).unwrap_err();
    let with = attached(&xcrun, Some(&axe)).key(Key::Back).unwrap_err();

    for error in [without, with] {
        assert!(
            matches!(&error, DeviceError::Unsupported("back")),
            "{error:?}"
        );
        assert_eq!(error.to_string(), "back is not supported on this device");
    }
    assert!(axe.calls().is_empty());
}

#[test]
fn every_other_key_goes_through_axe() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage.fake("axe").build();
    let mut device = attached(&xcrun, Some(&axe));

    for (key, _) in AXE_KEYS {
        device.key(key).unwrap();
    }

    let expected: Vec<String> = AXE_KEYS
        .iter()
        .map(|(_, words)| to_the_simulator(words))
        .collect();
    assert_eq!(axe.calls(), expected);
    assert_eq!(AXE_KEYS.len() + 1, Key::ALL.len());
}

#[test]
fn tree_parses_what_axe_describes() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage.fake("axe").on(DESCRIBE, says(SCREEN)).build();
    let mut device = attached(&xcrun, Some(&axe));

    let tree = device.tree().unwrap();

    assert_eq!(tree.role, "screen");
    assert_eq!(tree.find("e9").unwrap().name, "Sign in");
    assert!(tree.find("e2").is_none());
    assert_eq!(axe.calls(), lines(&[DESCRIBE]));
}

#[test]
fn tap_goes_to_a_point_or_to_the_centre_of_an_element() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage.fake("axe").on(DESCRIBE, says(SCREEN)).build();
    let mut device = attached(&xcrun, Some(&axe));

    device.tap(&Target::Point { x: 10, y: 20 }).unwrap();
    device.tree().unwrap();
    device.tap(&Target::Element("e9".to_owned())).unwrap();
    device.tap(&Target::Element("e2".to_owned())).unwrap();

    assert_eq!(
        axe.calls(),
        lines(&[
            &to_the_simulator("tap -x 10 -y 20"),
            DESCRIBE,
            &to_the_simulator("tap -x 187 -y 142"),
            &to_the_simulator("tap -x 196 -y 438"),
        ])
    );
}

#[test]
fn tap_needs_a_known_element_that_is_on_the_screen() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage.fake("axe").on(DESCRIBE, says(SCREEN)).build();
    let mut device = attached(&xcrun, Some(&axe));

    let before_any_snapshot = device.tap(&Target::Element("e9".to_owned())).unwrap_err();
    device.tree().unwrap();
    let unknown = device.tap(&Target::Element("e99".to_owned())).unwrap_err();
    let without_a_frame = device.tap(&Target::Element("e11".to_owned())).unwrap_err();

    assert!(
        matches!(&before_any_snapshot, DeviceError::NoSuchElement(reference) if reference == "e9")
    );
    assert!(matches!(&unknown, DeviceError::NoSuchElement(reference) if reference == "e99"));
    assert!(matches!(&without_a_frame, DeviceError::NotOnScreen(reference) if reference == "e11"));
    assert_eq!(axe.calls(), lines(&[DESCRIBE]));
}

#[test]
fn type_text_hands_the_text_over_where_nobody_else_reads_it() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let typing = to_the_simulator("type --stdin");
    let axe = stage
        .fake("axe")
        .on(DESCRIBE, says(SCREEN))
        .hearing(&typing, says(""))
        .build();
    let mut device = attached(&xcrun, Some(&axe));
    device.tree().unwrap();

    device.type_text("pat@example.com", Some("e5")).unwrap();
    device.type_text("it's a $HOME; test", None).unwrap();
    device.type_text("", None).unwrap();
    device.type_text("-5", None).unwrap();

    assert_eq!(
        axe.calls(),
        lines(&[
            DESCRIBE,
            &to_the_simulator("tap -x 196 -y 302"),
            &typing,
            &typing,
            &typing,
        ])
    );
    assert_eq!(axe.heard(), "pat@example.comit's a $HOME; test-5");
}

#[test]
fn swipe_names_both_ends() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage.fake("axe").build();
    let mut device = attached(&xcrun, Some(&axe));

    device.swipe((196, 700), (196, 200)).unwrap();

    assert_eq!(
        axe.calls(),
        lines(&[&to_the_simulator(
            "swipe --start-x 196 --start-y 700 --end-x 196 --end-y 200"
        )])
    );
}

#[test]
fn what_axe_complains_about_is_reported() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage
        .fake("axe")
        .on(DESCRIBE, fails("Error: Simulator is not booted"))
        .build();
    let mut device = attached(&xcrun, Some(&axe));

    let error = device.tree().unwrap_err();

    assert_eq!(
        error.to_string(),
        format!("axe describe-ui --udid {UDID} failed: Error: Simulator is not booted")
    );
    assert!(device.tap(&Target::Element("e1".to_owned())).is_err());
}

#[test]
fn an_answer_that_is_not_json_is_a_parse_error() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage);
    let axe = stage
        .fake("axe")
        .on(DESCRIBE, says("Accessibility is not ready\n"))
        .build();
    let mut device = attached(&xcrun, Some(&axe));

    let error = device.tree().unwrap_err();

    assert!(matches!(&error, DeviceError::Parse(_)), "{error:?}");
}

#[test]
fn the_screen_is_measured_again_after_it_is_rotated() {
    let stage = Stage::open();
    let screen = |width: u32, height: u32| {
        says(&format!(
            r#"[{{"type":"Application","frame":{{"x":0,"y":0,"width":{width},"height":{height}}}}}]"#
        ))
    };
    let xcrun = xcrun(&stage);
    let axe = stage
        .fake("axe")
        .in_turns(DESCRIBE, &[screen(402, 874), screen(874, 402)])
        .build();
    let mut device = attached(&xcrun, Some(&axe));

    assert_eq!(device.touch_size().unwrap(), (402, 874));
    assert_eq!(device.touch_size().unwrap(), (874, 402));
}
