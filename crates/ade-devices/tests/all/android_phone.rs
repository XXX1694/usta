use std::io::Cursor;

use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::live::{Act, Button, Pace, Phase, Place, State, Touch};
use ade_devices::{Device, DeviceError, Key, Setting, Target, Theme};
use image::{ImageFormat, Rgb, RgbImage};

use crate::support::emulator::until;
use crate::support::{Fake, Script, Stage, Turn, fails, lines, prints, says};

const PHONE: &str = "R58N12ABCDE";
const APP: &str = "com.example.shop";
const LOGIN: &str = include_str!("../fixtures/login_dump.xml");
const SHADE: &str = include_str!("../fixtures/dumpsys_window_shade.txt");
const SHOT: &str = "-s R58N12ABCDE exec-out screencap -p";
const DUMP: &str = "-s R58N12ABCDE exec-out uiautomator dump /dev/tty";
const FRONT: &str = "-s R58N12ABCDE shell <dumpsys window | grep -e mCurrentFocus -e mFocusedApp>";
const PACKAGE: &str = "-s R58N12ABCDE shell dumpsys package com.example.shop";
const PATH: &str = "-s R58N12ABCDE shell pm path com.example.shop";
const OPENS: &str =
    "-s R58N12ABCDE shell monkey -p com.example.shop -c android.intent.category.LAUNCHER 1";
const DEBUG_BUILD: &str = "Packages:\n  Package [com.example.shop] (3f1):\n    \
    pkgFlags=[ DEBUGGABLE HAS_CODE ALLOW_CLEAR_USER_DATA ALLOW_BACKUP ]\n";
const FROM_THE_STORE: &str =
    "Packages:\n  Package [com.example.shop] (3f1):\n    pkgFlags=[ HAS_CODE ALLOW_BACKUP ]\n";

fn in_front(app: &str) -> Turn {
    says(&format!(
        "  mCurrentFocus=Window{{4f1a2 u0 {app}/{app}.MainActivity}}\n  \
         mFocusedApp=ActivityRecord{{6b1d0c5 u0 {app}/.MainActivity t12}}\n"
    ))
}

fn shot() -> Turn {
    let mut bytes = Cursor::new(Vec::new());
    let picture = RgbImage::from_pixel(100, 200, Rgb([9, 90, 200]));
    picture.write_to(&mut bytes, ImageFormat::Png).unwrap();
    prints(bytes.get_ref())
}

fn a_phone_with_the_app(stage: &Stage) -> Script {
    stage
        .fake("adb")
        .on(PATH, says("package:/data/app/base.apk\n"))
        .on(PACKAGE, says(DEBUG_BUILD))
        .on(DUMP, says(LOGIN))
        .on(SHOT, shot())
        .on(
            "-s R58N12ABCDE shell getprop ro.product.model",
            says("SM-G973F\n"),
        )
        .on(
            "-s R58N12ABCDE shell wm size",
            says("Physical size: 100x200\n"),
        )
        .on(
            "-s R58N12ABCDE shell wm density",
            says("Physical density: 160\n"),
        )
}

fn attached(adb: &Fake) -> AndroidDevice {
    Sdk::with(adb.program(), None)
        .attach_a_phone(PHONE)
        .unwrap()
}

#[test]
fn a_phone_is_opened_read_and_touched_like_an_emulator() {
    let stage = Stage::open();
    let adb = a_phone_with_the_app(&stage)
        .on(FRONT, in_front(APP))
        .build();
    let mut device = attached(&adb);

    device.open(APP).unwrap();
    let tree = device.tree().unwrap();
    device.tap(&Target::Element("e13".to_owned())).unwrap();
    device.type_text("ada", None).unwrap();
    device.key(Key::Back).unwrap();
    device.screenshot().unwrap();
    device.key(Key::Home).unwrap();
    device.stop().unwrap();

    assert_eq!(tree.find("e13").unwrap().name, "Sign in");
    assert_eq!(device.lasting_name().as_deref(), Some(PHONE));
    let calls: Vec<String> = adb
        .calls()
        .into_iter()
        .filter(|call| call != FRONT)
        .collect();
    assert_eq!(
        calls,
        lines(&[
            PATH,
            PACKAGE,
            OPENS,
            DUMP,
            "-s R58N12ABCDE shell input tap 540 1166",
            "-s R58N12ABCDE shell sh",
            "-s R58N12ABCDE shell input keyevent 4",
            SHOT,
            "-s R58N12ABCDE shell input keyevent 3",
        ])
    );
}

#[test]
fn only_the_app_that_is_built_here_may_be_used_on_a_phone() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(PATH, says("package:/data/app/base.apk\n"))
        .on(PACKAGE, says(FROM_THE_STORE))
        .build();
    let mut device = attached(&adb);

    for target in [APP, "https://example.com"] {
        let error = device.open(target).unwrap_err();
        assert!(
            error.to_string().contains("the phone of a person"),
            "{error}"
        );
    }
    for refused in [
        device.tree().map(drop),
        device.tap(&Target::Point { x: 1, y: 2 }),
        device.type_text("hello", None),
        device.swipe((1, 2), (3, 4)),
        device.key(Key::Enter),
        device.screenshot().map(drop),
    ] {
        let error = refused.unwrap_err();
        assert!(error.to_string().contains("open_app first"), "{error}");
    }
    let is_an_act = |call: &String| call.contains("monkey") || call.contains(" input ");
    assert!(!adb.calls().iter().any(is_an_act), "{:?}", adb.calls());
}

#[test]
fn who_leaves_the_app_touches_nothing_until_it_is_open_again() {
    let stage = Stage::open();
    let adb = a_phone_with_the_app(&stage)
        .on(FRONT, in_front("com.whatsapp"))
        .build();
    let mut device = attached(&adb);
    device.open(APP).unwrap();

    let error = device.tap(&Target::Point { x: 1, y: 2 }).unwrap_err();

    assert_eq!(
        error.to_string(),
        "The phone shows com.whatsapp, not com.example.shop. This is the phone of a person: go \
         back with open_app, or ask the person to do this step."
    );
    assert!(!adb.calls().iter().any(|call| call.contains(" input ")));
}

#[test]
fn the_open_shade_of_a_phone_is_touched_by_nobody_but_the_person() {
    let stage = Stage::open();
    let adb = a_phone_with_the_app(&stage).on(FRONT, says(SHADE)).build();
    let mut device = attached(&adb);
    device.open(APP).unwrap();

    let error = device.tap(&Target::Point { x: 1, y: 2 }).unwrap_err();

    let told = error.to_string();
    assert!(told.contains("The phone shows NotificationShade"), "{told}");
    assert!(!adb.calls().iter().any(|call| call.contains(" input ")));
}

#[test]
fn the_settings_of_a_phone_and_other_apps_are_left_alone() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let mut device = attached(&adb);

    let error = device.set(&Setting::Theme(Theme::Dark), APP).unwrap_err();
    assert!(error.to_string().contains("its settings stay"), "{error}");
    device.quit_app("com.whatsapp").unwrap();
    assert!(adb.calls().is_empty(), "{:?}", adb.calls());
}

#[test]
fn a_phone_is_never_shut_down_and_an_emulator_is_no_phone() {
    let stage = Stage::open();
    let adb = stage.fake("adb").build();
    let sdk = Sdk::with(adb.program(), None);

    for serial in ["emulator-5554", "", "-s", "a;reboot"] {
        assert!(sdk.attach_a_phone(serial).is_err(), "{serial}");
    }
    assert!(sdk.shut_down(PHONE).is_err());
    assert!(adb.calls().is_empty());
}

#[test]
fn a_person_sees_the_phone_and_touches_it_wherever_it_is() {
    let stage = Stage::open();
    let adb = a_phone_with_the_app(&stage)
        .on(FRONT, in_front("com.whatsapp"))
        .build();
    let device = attached(&adb);
    let live = device.live().unwrap();
    assert_eq!(live.model(), "SM-G973F");
    assert_eq!(live.shape().map(|shape| shape.screen), Some((100., 200.)));
    let source = live.status().borrow().source.clone();
    assert_eq!(
        source.not_the_best.as_deref(),
        Some("A phone has no live stream here, screenshots instead")
    );
    live.pace(Pace::Full);
    until("a picture", || live.status().borrow().state == State::Live);

    let hand = live.hand();
    for phase in [Phase::Down, Phase::Up] {
        hand.send(Act::Touch(Touch::one(phase, Place::new(0.5, 0.25))));
    }
    hand.send(Act::Button(Button::Home));
    until("the touch and the button", || {
        let calls = adb.calls();
        let has = |call: &str| calls.iter().any(|known| known == call);
        has("-s R58N12ABCDE shell input tap 50 50") && has("-s R58N12ABCDE shell input keyevent 3")
    });
    live.close();
}

#[test]
fn a_phone_that_goes_away_leaves_its_last_picture_and_a_reason() {
    for (said, why) in [
        (
            "adb: device 'R58N12ABCDE' not found",
            "The phone is gone. Check the cable.",
        ),
        (
            "adb: device offline",
            "The phone does not answer. Unlock it and check the cable.",
        ),
        (
            "adb: device unauthorized.\nThis adb server's $ADB_VENDOR_KEYS is not set",
            "The phone does not allow USB debugging any more.",
        ),
    ] {
        let stage = Stage::open();
        let adb = stage
            .fake("adb")
            .in_turns(SHOT, &[shot(), fails(said)])
            .build();
        let live = attached(&adb).live().unwrap();
        live.pace(Pace::Full);
        until("the loss", || {
            matches!(live.status().borrow().state, State::Lost { .. })
        });
        let state = live.status().borrow().state.clone();
        assert_eq!(
            state,
            State::Lost {
                why: why.to_owned(),
                retrying: true
            }
        );
        assert!(live.pictures().borrow().is_some(), "the last picture stays");
        live.close();
    }
}

#[test]
fn what_adb_refuses_is_said() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(PATH, says("package:/data/app/base.apk\n"))
        .on(PACKAGE, fails("adb: device 'R58N12ABCDE' not found"))
        .build();
    let error = attached(&adb).open(APP).unwrap_err();
    assert!(matches!(error, DeviceError::Failed { .. }), "{error:?}");
}
