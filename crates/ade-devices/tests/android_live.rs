#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::thread::sleep;
use std::time::{Duration, Instant};

use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::{Device, FrameFormat, Key, Target};

const PNG: [u8; 4] = [0x89, b'P', b'N', b'G'];
const PATIENCE: Duration = Duration::from_secs(300);
const SETTLE: Duration = Duration::from_secs(3);
const COMES_WITHIN: Duration = Duration::from_secs(12);
const SETTINGS: &str = "com.android.settings";

fn reference(outline: &str, line_with: &str) -> Option<String> {
    let line = outline.lines().find(|line| line.contains(line_with))?;
    let from = line.rfind('[')? + 1;
    Some(line[from..line.len() - 1].to_owned())
}

fn names(outline: &str) -> Vec<&str> {
    outline
        .lines()
        .filter_map(|line| line.split('"').nth(1))
        .collect()
}

fn screen(device: &mut AndroidDevice, what: &str) -> String {
    sleep(SETTLE);
    let outline = device.tree().unwrap().outline();
    println!("--- {what}\n{outline}");
    outline
}

fn screen_once(device: &mut AndroidDevice, what: &str, done: impl Fn(&str) -> bool) {
    let begun = Instant::now();
    while !done(&screen(device, what)) {
        assert!(begun.elapsed() < COMES_WITHIN, "{what} never came");
    }
}

fn drive(sdk: &Sdk, serial: &str) {
    let mut device = sdk.attach(serial).unwrap();
    device.open(SETTINGS).unwrap();
    let settings = screen(&mut device, "settings");
    assert!(settings.lines().count() > 5, "{settings}");

    let search = reference(&settings, "Search").expect("a search field in Settings");
    let place = device.place_of(&Target::Element(search.clone()));
    let taps = (1..=3).find(|_| {
        device.tap(&Target::Element(search.clone())).unwrap();
        screen(&mut device, "search") != settings
    });
    println!("--- the search came after {taps:?} taps at {place:?}");
    assert!(taps.is_some(), "the search never came");

    device.type_text("wifi 100%", None).unwrap();
    screen_once(&mut device, "typed", |shown| shown.contains("wifi 100%"));

    let shot = device.screenshot().unwrap();
    assert_eq!(shot.format, FrameFormat::Png);
    assert!(shot.bytes.starts_with(&PNG) && shot.bytes.len() > 10_000);

    device.key(Key::Back).unwrap();
    device.key(Key::Back).unwrap();
    let back = screen(&mut device, "back");
    assert_eq!(names(&back).first(), names(&settings).first());

    device.swipe((540, 1800), (540, 600)).unwrap();
    let scrolled = screen(&mut device, "scrolled");
    let seen = names(&back);
    let fresh: Vec<&str> = names(&scrolled)
        .into_iter()
        .filter(|name| !seen.contains(name) && !name.contains("free"))
        .collect();
    assert!(fresh.len() > 2, "the swipe showed nothing new: {fresh:?}");

    let unknown = device.open("com.example.usta.not.installed").unwrap_err();
    println!("--- unknown app: {unknown}");
    assert!(unknown.to_string().contains("is installed"), "{unknown}");
    device.key(Key::Home).unwrap();
}

#[test]
#[ignore = "boots a real Android emulator for some minutes: cargo test -p ade-devices --test android_live -- --ignored --nocapture"]
fn a_real_emulator_is_booted_driven_and_shut_down() {
    let sdk = Sdk::locate().unwrap();
    let avd = sdk.avds().unwrap().into_iter().next().expect("an AVD");
    let before = sdk.running().unwrap();
    assert!(before.is_empty(), "an emulator already runs: {before:?}");

    let serial = sdk.boot(&avd, PATIENCE).unwrap();
    println!("--- booted {avd} as {serial}");
    let again = sdk.boot(&avd, PATIENCE).unwrap();
    assert_eq!(again, serial);

    let driven = catch_unwind(AssertUnwindSafe(|| drive(&sdk, &serial)));
    sdk.shut_down(&serial).unwrap();
    for _ in 0..60 {
        if sdk.running().unwrap().is_empty() {
            break;
        }
        sleep(Duration::from_secs(1));
    }
    assert!(sdk.running().unwrap().is_empty());
    if let Err(panic) = driven {
        resume_unwind(panic);
    }
}
