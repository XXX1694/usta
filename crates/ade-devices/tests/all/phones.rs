use ade_devices::android::Sdk;
use ade_devices::phones::{
    Lookout, Make, NoTool, Phone, Snag, Way, parse_adb_phones, parse_iphones,
};

use crate::support::{Stage, fails, lines, says};

const LISTED: &str = "* daemon started successfully\n\
    List of devices attached\n\
    R58N12ABCDE            device usb:1-1 product:beyond1 model:SM_G973F device:beyond1 transport_id:3\n\
    emulator-5554          device product:sdk_gphone64 model:sdk_gphone64_arm64 device:emu64a transport_id:1\n\
    192.168.1.20:5555      device product:panther model:Pixel_7 device:panther transport_id:4\n\
    adb-39071-aBcDeF._adb-tls-connect._tcp device product:husky model:Pixel_8_Pro device:husky transport_id:8\n\
    adb-39072-aBcDeF (2)._adb-tls-connect._tcp offline transport_id:9\n\
    0a388e93               unauthorized usb:1-2 transport_id:5\n\
    ZX1G22                 offline usb:1-3 transport_id:6\n\
    LMQ850                 no permissions (missing udev rules? user is in the plugdev group); see [http://developer.android.com/tools/device.html] usb:1-4 transport_id:7\n\
    emulator-5556          offline transport_id:2\n\
    \n";
const IPHONES: &str = include_str!("../fixtures/devicectl_devices.json");

fn told(phones: &[Phone]) -> Vec<(&str, &str, Way, Option<Snag>)> {
    let told = |phone: &Phone| (phone.way, phone.snag);
    phones
        .iter()
        .map(|phone| {
            let (way, snag) = told(phone);
            (phone.serial.as_str(), phone.name.as_str(), way, snag)
        })
        .collect()
}

#[test]
fn adb_tells_phones_over_a_cable_and_over_wifi_from_emulators() {
    let phones = parse_adb_phones(LISTED);
    assert_eq!(
        told(&phones),
        [
            ("R58N12ABCDE", "SM G973F", Way::Cable, None),
            ("192.168.1.20:5555", "Pixel 7", Way::Wifi, None),
            (
                "adb-39071-aBcDeF._adb-tls-connect._tcp",
                "Pixel 8 Pro",
                Way::Wifi,
                None
            ),
            (
                "adb-39072-aBcDeF (2)._adb-tls-connect._tcp",
                "adb-39072-aBcDeF (2)._adb-tls-connect._tcp",
                Way::Wifi,
                Some(Snag::Offline)
            ),
            (
                "0a388e93",
                "0a388e93",
                Way::Cable,
                Some(Snag::AllowDebugging)
            ),
            ("ZX1G22", "ZX1G22", Way::Cable, Some(Snag::Offline)),
            ("LMQ850", "LMQ850", Way::Cable, Some(Snag::NoPermissions)),
        ]
    );
    assert_eq!(phones[0].id(), "android:R58N12ABCDE");
    assert!(phones[0].is_usable() && !phones[4].is_usable());
}

#[test]
fn devicectl_gives_every_iphone_its_own_reason() {
    let phones = parse_iphones(IPHONES).unwrap();
    assert_eq!(
        told(&phones),
        [
            (
                "00008120-000A1C2E3F40001E",
                "Aisha's iPhone",
                Way::Cable,
                None
            ),
            ("00008110-0011223344556677", "Kitchen iPad", Way::Wifi, None),
            (
                "00008101-0001AAAA2222001E",
                "iPhone 12",
                Way::Cable,
                Some(Snag::Trust)
            ),
            (
                "00008130-0002BBBB3333001E",
                "Test phone",
                Way::Cable,
                Some(Snag::DeveloperMode)
            ),
            (
                "00008030-0003CCCC4444002E",
                "Old phone",
                Way::Away,
                Some(Snag::Away)
            ),
            (
                "00008140-0004DDDD5555001C",
                "Locked phone",
                Way::Cable,
                Some(Snag::Unlock)
            ),
        ]
    );
    assert_eq!(phones[0].system, "iPhone 14 Pro Max, iOS 17.4.1");
    assert_eq!(phones[0].id(), "ios:00008120-000A1C2E3F40001E");
    assert!(
        phones[5].is_usable(),
        "a locked phone is offered with advice"
    );
    assert!(parse_iphones("a table").is_err());
}

#[test]
fn every_snag_says_something_of_its_own() {
    let mut told: Vec<&str> = Snag::ALL.iter().map(|snag| snag.told()).collect();
    told.sort_unstable();
    told.dedup();
    assert_eq!(told.len(), Snag::ALL.len());
}

#[test]
fn looking_for_phones_asks_two_questions_and_changes_nothing() {
    let stage = Stage::open();
    let adb = stage.fake("adb").on("devices -l", says(LISTED)).build();
    let xcrun = stage
        .fake("xcrun")
        .saving(
            "devicectl list devices --timeout 5 -q --json-output ",
            IPHONES.as_bytes(),
        )
        .build();
    let sdk = Sdk::with(adb.program(), None);
    let lookout = Lookout::with(Some(sdk), Some(xcrun.program()));

    let roll = lookout.look(&[Make::Android, Make::Iphone]);

    assert_eq!(roll.phones.len(), 13);
    assert!(roll.lacks.is_empty());
    assert!(roll.find("ios:00008120-000A1C2E3F40001E").is_some());
    assert_eq!(adb.calls(), lines(&["devices -l"]));
    assert_eq!(xcrun.calls().len(), 1);
    assert_eq!(lookout.look(&[Make::Android]).phones.len(), 7);
    assert_eq!(
        xcrun.calls().len(),
        1,
        "only who is asked for is looked for"
    );
}

#[test]
fn a_missing_adb_and_an_old_xcode_are_named() {
    let nothing = Lookout::with(None, None).look(&[Make::Android, Make::Iphone]);
    assert_eq!(nothing.lacks, [NoTool::Adb, NoTool::Xcode15]);

    let stage = Stage::open();
    let old = "xcrun: error: unable to find utility \"devicectl\", not a developer tool or in PATH";
    let xcrun = stage
        .fake("xcrun")
        .starting("devicectl list devices", fails(old))
        .build();
    let old = Lookout::with(None, Some(xcrun.program())).look(&[Make::Iphone]);
    assert_eq!(old.lacks, [NoTool::Xcode15]);

    let xcrun = stage
        .fake("silent/xcrun")
        .starting("devicectl list devices", fails("CoreDevice is busy"))
        .build();
    let silent = Lookout::with(None, Some(xcrun.program())).look(&[Make::Iphone]);
    assert!(silent.lacks.is_empty() && silent.phones.is_empty());
}
