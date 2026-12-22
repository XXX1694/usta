#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::Cursor;
use std::time::{Duration, Instant};

use ade_devices::ios::{IosDevice, Simctl};
use ade_devices::{Device, DeviceError};
use image::{ImageFormat, Rgba, RgbaImage};
use support::{Fake, Script, Stage, lines, mutters, prints, says, stalls};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const DISPLAYS: &str = "--output json displays --udid 0A1B2C3D-1111-4AAA-8BBB-000000000001";
const HELP: &str = "simctl help io";
const SHOT_TO_FILE: &str = "simctl io 0A1B2C3D-1111-4AAA-8BBB-000000000001 screenshot --type=png /";
const OFF: &str = r#"{"command":"displays","data":{},"didError":true,"error":{"code":"notBooted","message":"Shop iPhone 17 Pro is not booted. Boot it first, for example with xcrun simctl boot 0A1B2C3D-1111-4AAA-8BBB-000000000001."},"nextSteps":[],"schema":"axe.output.command-result","schemaVersion":"1"}"#;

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

fn says_and_fails(text: &str) -> support::Turn {
    prints(text.as_bytes()).failing()
}
