#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::thread::sleep;
use std::time::Duration;

use ade_devices::ios::{IosDevice, Simctl, parse_ui};
use ade_devices::{Device, DeviceError, Target};
use support::{Fake, Script, Stage, fails, lines, says};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const MOTION: &str = include_str!("fixtures/ios/motion_page.json");
const MOTION_POINTS: &str = include_str!("fixtures/ios/motion_page_points.jsonl");
const TEXT_SIZE: &str = include_str!("fixtures/ios/text_size_page.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const DESCRIBE: &str = "describe-ui --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const SERVE: &str = "serve --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const PASTE: &str =
    "key-combo --modifiers 227 --key 25 --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const MOTION_OUTLINE: &str = r#"- screen
  - application "Settings" [e1]
    - button "Accessibility" [e12]
    - heading "Motion" [e13]
    - scrollarea [e22]
      - switch "Reduce Motion" value="0" [e23]
      - switch "Auto-Play Animated Images" value="1" [e26]
      - switch "Auto-Play Video Previews" value="1" [e29]
      - switch "Auto-Play Message Effects" value="1" [e32]
      - switch "Prefer Non-Blinking Cursor" value="0" [e35]
      - switch "Limit Frame Rate" value="0" [e38]
"#;

fn xcrun(stage: &Stage) -> Script {
    stage
        .fake("xcrun")
        .on("simctl list devices --json", says(SIMULATORS))
}

fn attached(xcrun: &Fake, axe: &Fake) -> IosDevice {
    Simctl::with(xcrun.program().with(&["simctl"]), Some(axe.program()))
        .attach(UDID)
        .unwrap()
}

#[test]
fn rows_that_the_tree_leaves_empty_are_read_point_by_point() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage
        .fake("axe")
        .on(DESCRIBE, says(MOTION))
        .hearing(SERVE, says(MOTION_POINTS))
        .build();
    let mut device = attached(&xcrun, &axe);

    let outline = device.tree().unwrap().outline();

    let listed: String = outline
        .lines()
        .filter(|line| !line.contains("- text ") && !line.contains("scroll bar"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(listed, MOTION_OUTLINE);
    assert_eq!(
        axe.heard(),
        "describe-ui --point 201,160\n\
         describe-ui --point 201,276\n\
         describe-ui --point 201,329\n\
         describe-ui --point 201,382\n\
         describe-ui --point 201,499\n\
         describe-ui --point 201,600\n"
    );
}

#[test]
fn a_switch_is_tapped_on_its_knob_and_not_on_its_label() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage
        .fake("axe")
        .on(DESCRIBE, says(MOTION))
        .hearing(SERVE, says(MOTION_POINTS))
        .build();
    let mut device = attached(&xcrun, &axe);

    device.tree().unwrap();
    device.tap(&Target::Element("e23".to_owned())).unwrap();

    assert_eq!(
        axe.calls().last().unwrap(),
        &format!("tap -x 336 -y 160 --udid {UDID}")
    );
}

#[test]
fn rows_nobody_answers_for_are_named_by_their_identifier() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage
        .fake("axe")
        .on(DESCRIBE, says(MOTION))
        .on(SERVE, fails("Error: Unknown option 'serve'"))
        .build();
    let mut device = attached(&xcrun, &axe);

    let outline = device.tree().unwrap().outline();

    assert!(
        outline.contains("- group \"REDUCE_MOTION\" [e23]"),
        "{outline}"
    );
    assert!(
        outline.contains("- group \"REFRESH_RATE\" [e28]"),
        "{outline}"
    );
}

#[test]
fn what_a_page_says_twice_is_listed_once() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage.fake("axe").on(DESCRIBE, says(TEXT_SIZE)).build();
    let mut device = attached(&xcrun, &axe);

    let outline = device.tree().unwrap().outline();

    let times = |words: &str| outline.matches(words).count();
    assert_eq!(times("\"Larger Text, Off\""), 1, "{outline}");
    assert_eq!(times("\"On/Off Labels\""), 1, "{outline}");
    assert_eq!(
        times("switch \"On/Off Labels\" value=\"0\""),
        1,
        "{outline}"
    );
    assert_eq!(times("Vertical scroll bar"), 1, "{outline}");
    assert_eq!(times("genericelement"), 0, "{outline}");
    assert_eq!(times("- image ["), 0, "{outline}");
}

#[test]
fn a_title_named_like_its_app_is_kept() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let page = r#"[{"type":"Application","AXLabel":"Settings","children":[
        {"type":"Heading","AXLabel":"Settings","children":[]},
        {"type":"Button","AXLabel":"General","children":[
            {"type":"Image","AXLabel":"","children":[]},
            {"type":"StaticText","AXLabel":"General","children":[]}]}]}]"#;
    let axe = stage.fake("axe").on(DESCRIBE, says(page)).build();

    let outline = attached(&xcrun, &axe).tree().unwrap().outline();

    assert_eq!(
        outline,
        "- screen\n  - application \"Settings\" [e1]\n    - heading \"Settings\" [e2]\n    \
         - button \"General\" [e3]\n"
    );
}

#[test]
fn text_the_keyboard_has_no_key_for_is_pasted() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(&format!("simctl pbpaste {UDID}"), says("old clip"))
        .hearing(&format!("simctl pbcopy {UDID}"), says(""))
        .build();
    let axe = stage
        .fake("axe")
        .on(
            &format!("type --stdin --udid {UDID}"),
            fails("Error: The US keyboard layout has no key for the character 'П'."),
        )
        .build();
    let mut device = attached(&xcrun, &axe);

    device.type_text("Привет, мир", None).unwrap();

    assert_eq!(xcrun.heard(), "Привет, мир");
    assert_eq!(axe.calls().last().unwrap(), PASTE);
    let calls = xcrun.calls_once_there_are(4);
    let copy = format!("simctl pbcopy {UDID}");
    assert_eq!(
        calls[1..],
        [format!("simctl pbpaste {UDID}"), copy.clone(), copy]
    );
    sleep(Duration::from_millis(200));
    assert_eq!(
        xcrun.heard(),
        "Привет, мирold clip",
        "the old clipboard was not put back"
    );
}

#[test]
fn any_other_failure_to_type_is_not_pasted_over() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage
        .fake("axe")
        .on(
            &format!("type --stdin --udid {UDID}"),
            fails("Error: Shop iPhone 17 Pro is not booted."),
        )
        .build();
    let mut device = attached(&xcrun, &axe);

    let error = device.type_text("мир", None).unwrap_err();

    assert!(error.to_string().contains("is not booted"), "{error}");
    assert_eq!(xcrun.calls(), lines(&["simctl list devices --json"]));
}

#[test]
fn a_failed_typing_does_not_say_what_was_typed() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage
        .fake("axe")
        .in_turns(
            &format!("type --stdin --udid {UDID}"),
            &[
                fails("Error: Shop iPhone 17 Pro is not booted."),
                fails("Error: could not send hunter2 to the simulator."),
            ],
        )
        .build();
    let mut device = attached(&xcrun, &axe);

    let plain = device.type_text("hunter2", None).unwrap_err().to_string();
    let quoted = device.type_text("hunter2", None).unwrap_err().to_string();

    assert!(plain.ends_with("is not booted."), "{plain}");
    assert_eq!(
        quoted,
        format!("axe type --stdin --udid {UDID} failed: the text could not be typed")
    );
}

#[test]
fn an_app_that_is_missing_and_an_address_nobody_opens_are_named() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(
            &format!("simctl launch {UDID} com.example.absent"),
            fails(
                "An error was encountered processing the command (domain=FBSOpenApplicationServiceErrorDomain, code=4):\n\
                 Simulator device failed to launch com.example.absent.\n\
                 Underlying error (domain=FBSOpenApplicationServiceErrorDomain, code=4):\n\
                 \tThe request to open \"com.example.absent\" failed.\n",
            ),
        )
        .on(
            &format!("simctl get_app_container {UDID} com.example.absent"),
            fails(
                "An error was encountered processing the command (domain=NSPOSIXErrorDomain, code=2):\n\
                 The operation couldn’t be completed. No such file or directory\n\
                 No such file or directory\n",
            ),
        )
        .on(
            &format!("simctl openurl {UDID} shop://x"),
            fails(
                "An error was encountered processing the command (domain=LSApplicationWorkspaceErrorDomain, code=115):\n\
                 Simulator device failed to open shop://x.\n\
                 Underlying error (domain=LSApplicationWorkspaceErrorDomain, code=115):\n\
                 \tThe operation couldn’t be completed. (LSApplicationWorkspaceErrorDomain error 115.)\n",
            ),
        )
        .build();
    let axe = stage.fake("axe").build();
    let mut device = attached(&xcrun, &axe);

    assert_eq!(
        device.open("com.example.absent").unwrap_err().to_string(),
        "no app with the bundle identifier com.example.absent is installed on this simulator"
    );
    assert_eq!(
        device.open("shop://x").unwrap_err().to_string(),
        "no app on this simulator opens shop: addresses"
    );
}

#[test]
fn an_app_is_not_called_missing_when_the_simulator_is_off() {
    let stage = Stage::open();
    let shutdown = "An error was encountered processing the command (domain=com.apple.CoreSimulator.SimError, code=405):\n\
                    Unable to lookup in current state: Shutdown\n";
    let xcrun = xcrun(&stage)
        .on(
            &format!("simctl launch {UDID} com.apple.Preferences"),
            fails(shutdown),
        )
        .on(
            &format!("simctl get_app_container {UDID} com.apple.Preferences"),
            fails(shutdown),
        )
        .build();
    let axe = stage.fake("axe").build();

    let error = attached(&xcrun, &axe)
        .open("com.apple.Preferences")
        .unwrap_err();

    assert!(
        error.to_string().contains("current state: Shutdown"),
        "{error}"
    );
}

#[test]
fn a_deeply_nested_app_is_still_read() {
    let nested = |depth: usize| {
        let open = r#"{"type":"Group","children":["#.repeat(depth);
        let close = "]}".repeat(depth);
        format!(r#"[{open}{{"type":"Button","AXLabel":"Deep","children":[]}}{close}]"#)
    };

    let tree = parse_ui(&nested(120)).unwrap();

    assert_eq!(
        tree.compact().outline(),
        "- screen\n  - button \"Deep\" [e121]\n"
    );
    let error = parse_ui(&nested(5000)).unwrap_err();
    assert!(matches!(&error, DeviceError::Parse(_)), "{error:?}");
}
