#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::Cursor;
use std::time::{Duration, Instant};

use ade_devices::ios::{IosDevice, Simctl, parse_ui};
use ade_devices::{Device, DeviceError, Target};
use image::{ImageFormat, Rgba, RgbaImage};
use support::{Fake, Script, Stage, fails, lines, mutters, prints, says, stalls};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const MOTION: &str = include_str!("fixtures/ios/motion_page.json");
const MOTION_POINTS: &str = include_str!("fixtures/ios/motion_page_points.jsonl");
const TEXT_SIZE: &str = include_str!("fixtures/ios/text_size_page.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const DESCRIBE: &str = "describe-ui --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const SERVE: &str = "serve --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const DISPLAYS: &str = "--output json displays --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const PASTE: &str =
    "key-combo --modifiers 227 --key 25 --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const HELP: &str = "simctl help io";
const SHOT_TO_FILE: &str = "simctl io 0A1B2C3D-1111-4AAA-8BBB-000000000001 screenshot --type=png /";
const OFF: &str = r#"{"command":"displays","data":{},"didError":true,"error":{"code":"notBooted","message":"Shop iPhone 17 Pro is not booted. Boot it first, for example with xcrun simctl boot 0A1B2C3D-1111-4AAA-8BBB-000000000001."},"nextSteps":[],"schema":"axe.output.command-result","schemaVersion":"1"}"#;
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

fn displays(width: u32, height: u32, rotation: u32) -> String {
    format!(
        r#"{{"command":"displays","data":{{"result":{{"activeScreen":{{"height":{height},"id":1,"orientation":"portrait","role":"main","rotation":{rotation},"scale":3,"state":"unknown","uuid":"5E1F0B6A-26D5-4C0E-9A7B-3D2C1F0E9A26","width":{width}}},"name":"Shop iPhone 17 Pro","otherScreens":[],"udid":"{UDID}"}}}},"didError":false,"nextSteps":[],"schema":"axe.output.command-result","schemaVersion":"1"}}"#
    )
}

fn portrait_picture() -> Vec<u8> {
    let mut picture = RgbaImage::from_pixel(2, 3, Rgba([0, 0, 0, 255]));
    picture.put_pixel(0, 2, Rgba([255, 0, 0, 255]));
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

fn red_corner(png: &[u8]) -> ((u32, u32), (u32, u32)) {
    let picture = image::load_from_memory_with_format(png, ImageFormat::Png)
        .unwrap()
        .into_rgba8();
    let at = picture
        .enumerate_pixels()
        .find(|(_, _, pixel)| pixel.0 == [255, 0, 0, 255])
        .map(|(x, y, _)| (x, y))
        .unwrap();
    (picture.dimensions(), at)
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
        .hearing(&format!("simctl pbcopy {UDID}"), says(""))
        .build();
    let axe = stage
        .fake("axe")
        .on(
            &format!("type <Привет, мир> --udid {UDID}"),
            fails("Error: The US keyboard layout has no key for the character 'П'."),
        )
        .build();
    let mut device = attached(&xcrun, &axe);

    device.type_text("Привет, мир", None).unwrap();

    assert_eq!(xcrun.heard(), "Привет, мир");
    assert_eq!(axe.calls().last().unwrap(), PASTE);
}

#[test]
fn any_other_failure_to_type_is_not_pasted_over() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage
        .fake("axe")
        .on(
            &format!("type мир --udid {UDID}"),
            fails("Error: Shop iPhone 17 Pro is not booted."),
        )
        .build();
    let mut device = attached(&xcrun, &axe);

    let error = device.type_text("мир", None).unwrap_err();

    assert!(error.to_string().contains("is not booted"), "{error}");
    assert_eq!(xcrun.calls(), lines(&["simctl list devices --json"]));
}

#[test]
fn the_touch_size_is_the_active_screen() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage).build();
    let axe = stage
        .fake("axe")
        .in_turns(
            DISPLAYS,
            &[says(&displays(402, 874, 0)), says(&displays(874, 402, 90))],
        )
        .build();
    let mut device = attached(&xcrun, &axe);

    assert_eq!(device.touch_size().unwrap(), (402, 874));
    assert_eq!(device.touch_size().unwrap(), (874, 402));
    assert_eq!(axe.calls(), lines(&[DISPLAYS, DISPLAYS]));
}

#[test]
fn a_picture_stands_upright_whichever_way_the_simulator_is_turned() {
    let turned = [
        (displays(402, 874, 0), (2, 3), (0, 2)),
        (displays(874, 402, 90), (3, 2), (0, 0)),
        (displays(402, 874, 180), (2, 3), (1, 0)),
        (displays(874, 402, 270), (3, 2), (2, 1)),
    ];
    for (said, size, corner) in turned {
        let stage = Stage::open();
        let xcrun = xcrun(&stage)
            .on(HELP, mutters("Saves a screenshot to the specified file."))
            .saving(SHOT_TO_FILE, &portrait_picture())
            .build();
        let axe = stage.fake("axe").on(DISPLAYS, says(&said)).build();

        let frame = attached(&xcrun, &axe).screenshot().unwrap();

        assert_eq!(red_corner(&frame.bytes), (size, corner), "{said}");
    }
}

#[test]
fn a_simulator_that_is_off_is_not_asked_for_a_picture() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(HELP, mutters("Saves a screenshot to the specified file."))
        .build();
    let off = Script::on(stage.fake("axe"), DISPLAYS, says_and_fails(OFF)).build();
    let mut device = attached(&xcrun, &off);

    let error = device.screenshot().unwrap_err();

    assert_eq!(
        error.to_string(),
        format!(
            "axe --output json displays --udid failed: Shop iPhone 17 Pro is not booted. Boot it \
             first, for example with xcrun simctl boot {UDID}."
        )
    );
    assert_eq!(xcrun.calls(), lines(&["simctl list devices --json"]));
}

#[test]
fn a_picture_that_never_comes_is_not_asked_for_twice() {
    let stage = Stage::open();
    let promised = "Saves a screenshot (use \"-\" for stdout).";
    let xcrun = xcrun(&stage)
        .on(HELP, mutters(promised))
        .on(
            &format!("simctl io {UDID} screenshot --type=png -"),
            stalls(60),
        )
        .build();
    let mut device = Simctl::with(xcrun.program().with(&["simctl"]), None)
        .attach(UDID)
        .unwrap();
    let begun = Instant::now();

    let error = device.screenshot().unwrap_err();

    assert!(matches!(&error, DeviceError::TimedOut(_)), "{error:?}");
    assert!(begun.elapsed() < Duration::from_secs(12));
    assert_eq!(xcrun.calls().len(), 3);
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

fn says_and_fails(text: &str) -> support::Turn {
    prints(text.as_bytes()).failing()
}
