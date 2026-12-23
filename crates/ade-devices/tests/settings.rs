#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ade_devices::android::{AndroidDevice, Sdk};
use ade_devices::ios::{IosDevice, Simctl};
use ade_devices::live::{Act, Grip, Live, Memory, Picture, Side, Source, Turn};
use ade_devices::{
    Before, Device, DeviceError, Orientation, Setting, TextSize, Theme, turn_back, turn_to,
};
use serde_json::json;
use support::peer::{Reply, browser};
use support::{Fake, Script, Stage, fails, lines, says};

const SIMULATORS: &str = include_str!("fixtures/simulators.json");
const UDID: &str = "0A1B2C3D-1111-4AAA-8BBB-000000000001";
const SHOP: &str = "com.example.shop";

fn adb(words: &str) -> String {
    format!("-s emulator-5554 shell {words}")
}

fn phone(adb: &Fake) -> AndroidDevice {
    Sdk::with(adb.program(), None)
        .attach("emulator-5554")
        .unwrap()
}

fn xcrun(stage: &Stage) -> Script {
    stage
        .fake("xcrun")
        .on("simctl list devices --json", says(SIMULATORS))
}

fn iphone(xcrun: &Fake) -> IosDevice {
    Simctl::with(xcrun.program().with(&["simctl"]), None)
        .attach(UDID)
        .unwrap()
}

#[test]
fn an_android_phone_gets_its_own_values_back() {
    let stage = Stage::open();
    let adb = stage
        .fake("adb")
        .on(&adb("cmd uimode night"), says("Night mode: auto\n"))
        .on(&adb("settings get system font_scale"), says("null\n"))
        .on(
            &adb("cmd locale get-app-locales com.example.shop"),
            says("Locales for com.example.shop for user 0 are [kk-KZ]\n"),
        )
        .build();
    let mut phone = phone(&adb);
    let settings = [
        Setting::Theme(Theme::Dark),
        Setting::TextSize(TextSize::Large),
        Setting::Language("ru".to_owned()),
    ];
    let before = settings.map(|setting| phone.set(&setting, SHOP).unwrap());
    for before in &before {
        phone.put_back(before).unwrap();
    }
    phone.quit_app(SHOP).unwrap();
    phone.quit_app("https://example.com").unwrap();
    let said = adb.calls();
    let said: Vec<&str> = said
        .iter()
        .map(|call| call.trim_start_matches("-s emulator-5554 shell "))
        .collect();
    assert_eq!(
        said,
        [
            "cmd uimode night",
            "cmd uimode night yes",
            "settings get system font_scale",
            "settings put system font_scale 1.3",
            "cmd locale get-app-locales com.example.shop",
            "cmd locale set-app-locales com.example.shop --locales 'ru'",
            "cmd uimode night auto",
            "settings delete system font_scale",
            "cmd locale set-app-locales com.example.shop --locales 'kk-KZ'",
            "am force-stop com.example.shop",
        ]
    );
}

#[test]
fn a_setting_that_went_wrong_halfway_is_put_back_at_once() {
    let stage = Stage::open();
    let put = adb("settings put system font_scale 2.0");
    let adb = stage
        .fake("adb")
        .on(&adb("settings get system font_scale"), says("1.15\n"))
        .on(&put, fails("the connection was lost"))
        .build();
    let huge = Setting::TextSize(TextSize::Huge);
    assert!(phone(&adb).set(&huge, SHOP).is_err());
    let last = adb.calls().pop().unwrap();
    assert!(
        last.ends_with("settings put system font_scale 1.15"),
        "{last}"
    );
}

#[test]
fn a_page_in_the_phones_browser_has_no_language_of_its_own() {
    let stage = Stage::open();
    let (adb, xcrun) = (stage.fake("adb").build(), xcrun(&stage).build());
    let russian = Setting::Language("ru".to_owned());
    let page = "http://10.0.2.2:5173/";
    for refused in [
        phone(&adb).set(&russian, page),
        iphone(&xcrun).set(&russian, page),
    ] {
        assert!(
            matches!(refused, Err(DeviceError::Refused(_))),
            "{refused:?}"
        );
    }
    assert!(adb.calls().is_empty());
}

#[test]
fn a_simulator_gets_its_own_values_back_and_an_app_is_launched_in_a_language() {
    let stage = Stage::open();
    let xcrun = xcrun(&stage)
        .on(&format!("simctl ui {UDID} appearance"), says("light\n"))
        .on(
            &format!("simctl ui {UDID} content_size"),
            says("extra-large\n"),
        )
        .build();
    let mut iphone = iphone(&xcrun);
    let theme = iphone.set(&Setting::Theme(Theme::Dark), SHOP).unwrap();
    let size = Setting::TextSize(TextSize::Huge);
    let size = iphone.set(&size, SHOP).unwrap();
    let tongue = Setting::Language("ru".to_owned());
    let tongue = iphone.set(&tongue, SHOP).unwrap();
    iphone.open(SHOP).unwrap();
    for before in [&tongue, &size, &theme] {
        iphone.put_back(before).unwrap();
    }
    iphone.open(SHOP).unwrap();
    let calls = xcrun.calls();
    let calls: Vec<String> = calls[1..]
        .iter()
        .map(|call| call.replace(UDID, "IT"))
        .collect();
    assert_eq!(
        calls,
        lines(&[
            "simctl ui IT appearance",
            "simctl ui IT appearance dark",
            "simctl ui IT content_size",
            "simctl ui IT content_size accessibility-extra-large",
            "simctl launch --terminate-running-process IT com.example.shop -AppleLanguages (ru) \
             -AppleLocale ru",
            "simctl terminate IT com.example.shop",
            "simctl ui IT content_size extra-large",
            "simctl ui IT appearance light",
            "simctl launch IT com.example.shop",
        ])
    );
}

#[test]
fn a_simulator_that_does_not_know_a_setting_says_so_and_is_not_touched() {
    let stage = Stage::open();
    let asks = format!("simctl ui {UDID} appearance");
    let xcrun = xcrun(&stage).on(&asks, says("unsupported\n")).build();
    let refused = iphone(&xcrun).set(&Setting::Theme(Theme::Dark), SHOP);
    assert!(matches!(refused, Err(DeviceError::Unsupported("theme"))));
    assert_eq!(xcrun.calls().last(), Some(&asks));
}

#[test]
fn a_web_page_is_told_and_untold_what_the_person_likes() {
    let mut peer = browser(|_, _| Reply::ok(json!({ "userAgent": "Chrome" })));
    let settings = [
        Setting::Theme(Theme::Dark),
        Setting::TextSize(TextSize::Large),
        Setting::Language("en-GB".to_owned()),
    ];
    let before = settings.map(|setting| peer.device.set(&setting, "").unwrap());
    let sideways = Setting::Orientation(Orientation::Landscape);
    assert!(peer.device.set(&sideways, "").is_err());
    let middle = peer.asked().len();
    for before in &before {
        peer.device.put_back(before).unwrap();
    }
    let asked = peer.asked();
    let of = |asked: &[(String, serde_json::Value)], wanted: &str| {
        let found = asked.iter().rfind(|(method, _)| method == wanted);
        found.map(|(_, params)| params.clone()).unwrap()
    };
    let (set, back) = asked.split_at(middle);
    let theme = |asked| of(asked, "Emulation.setEmulatedMedia")["features"][0]["value"].clone();
    assert_eq!((theme(set), theme(back)), (json!("dark"), json!("")));
    let size = |asked| of(asked, "Page.setFontSizes")["fontSizes"]["standard"].clone();
    assert_eq!((size(set), size(back)), (json!(20), json!(16)));
    let locale = |asked| of(asked, "Emulation.setLocaleOverride")["locale"].clone();
    assert_eq!((locale(set), locale(back)), (json!("en_GB"), json!("")));
    let accepts = |asked| of(asked, "Emulation.setUserAgentOverride")["acceptLanguage"].clone();
    assert_eq!((accepts(set), accepts(back)), (json!("en-GB"), json!(null)));
}

const AROUND: [Turn; 4] = [
    Turn::Upright,
    Turn::ThreeQuarters,
    Turn::Half,
    Turn::Quarter,
];

type Turned = Arc<Mutex<Vec<Side>>>;

fn lying(held: Turn) -> (Live, Turned) {
    let picture = |held: Turn| {
        let memory = Arc::new(Memory::blank(4 * 4 * 4).unwrap());
        Picture::rgba(memory, (4, 4), 16)
            .unwrap()
            .already_turned(held)
    };
    let turned = Turned::default();
    let notes = Arc::clone(&turned);
    let mut at = AROUND.iter().position(|turn| *turn == held).unwrap();
    let grip = Grip {
        turns: true,
        ..Grip::default()
    };
    let (live, feed) = Live::open("Pixel", Source::best("A stream", grip), move |act, feed| {
        if let Act::Turn(side) = act {
            notes.lock().unwrap().push(side);
            at = (at + if side == Side::Left { 1 } else { 3 }) % 4;
            feed.show(picture(AROUND[at]));
        }
        Ok(())
    });
    feed.show(picture(held));
    (live, turned)
}

fn held(live: &Live) -> Turn {
    live.pictures().borrow().as_ref().unwrap().held
}

#[test]
fn a_device_comes_back_the_way_it_was_held() {
    for (was, wanted) in [
        (Turn::Upright, Orientation::Landscape),
        (Turn::ThreeQuarters, Orientation::Portrait),
    ] {
        let (live, turned) = lying(was);
        let before = turn_to(&live, wanted).unwrap();
        assert_ne!(held(&live), was);
        turn_back(&live, &before).unwrap();
        assert_eq!((held(&live), turned.lock().unwrap().len()), (was, 2));
    }
}

#[test]
fn a_device_that_already_is_as_it_was_is_not_turned_again() {
    let (live, _) = lying(Turn::Upright);
    let before = turn_to(&live, Orientation::Landscape).unwrap();
    let kept = Before::known("orientation", "", before.was()).unwrap();

    let (booted_anew, turned) = lying(Turn::Upright);
    turn_back(&booted_anew, &kept).unwrap();
    assert_eq!(held(&booted_anew), Turn::Upright);

    booted_anew.hand().turn_for_usta(Side::Left);
    let gives_up = Instant::now() + Duration::from_secs(5);
    while turned.lock().unwrap().is_empty() {
        assert!(Instant::now() < gives_up, "the hand does nothing");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(turned.lock().unwrap()[0], Side::Left, "it was turned back");
    assert_eq!(before.said(), "portrait");
}
