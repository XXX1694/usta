use std::path::Path;

use ade_devices::android::Sdk;
use ade_devices::phones::{Lookout, Make};
use ade_devices::{ByCable, Program};
use tempfile::TempDir;

use crate::script::script;

const SHOP: &str = "com.example.shop";
const SERIAL: &str = "R58N12ABCDE";
const UDID: &str = "00008120-000A1C2E3F40001E";
const ADB: &str = r#"#!/bin/sh
echo "$*" >> "$(dirname "$0")/said"
case "$*" in
  *"dumpsys package com.example.shop") echo "pkgFlags=[ DEBUGGABLE HAS_CODE ]" ;;
  *"dumpsys package "*) echo "pkgFlags=[ HAS_CODE ]" ;;
  *" install -r "*broken*) echo "Failure [INSTALL_FAILED_VERSION_DOWNGRADE]"; exit 1 ;;
  *" install -r "*) echo "Performing Streamed Install"; echo Success ;;
  *" uninstall "*|*"pm clear"*) echo Success ;;
  *"pm grant"*DENIED) echo "java.lang.SecurityException: not a changeable permission" ;;
  *"am start"*lost*) echo "Error: Activity not started, unable to resolve Intent" ;;
  *" ls -ld "*missing*) echo "ls: files/missing: No such file or directory" >&2; exit 1 ;;
  *"exec-out run-as com.example.shop cat "*) printf 'cart' ;;
  *" pull "*) for last in "$@"; do :; done; echo film > "$last" ;;
  *"pidof -s com.example.shop") echo 4242 ;;
  *"logcat -b crash"*)
    echo "12-30 10:00:00.000 E/AndroidRuntime( 4000): FATAL EXCEPTION: main"
    echo "12-30 10:00:00.001 E/AndroidRuntime( 4000): Process: com.example.shop, PID: 4000" ;;
  *"--pid=4242") echo "12-30 10:01:00.000 I/Cart    ( 4242): cart opened" ;;
esac
"#;
const XCRUN: &str = r#"#!/bin/sh
echo "$*" | sed 's/ -q --json-output .*//' >> "$(dirname "$0")/said"
for last in "$@"; do :; done
case "$*" in
  *"info apps"*) cat > "$last" <<'APPS'
{ "info": { "outcome": "success" }, "result": { "apps": [
  { "appClip": false, "builtByDeveloper": true, "bundleIdentifier": "com.example.shop" },
  { "appClip": false, "builtByDeveloper": false, "bundleIdentifier": "com.whatsapp" }
] } }
APPS
  ;;
esac
"#;

pub struct Hook {
    folder: TempDir,
    pub cable: ByCable,
}

fn program(folder: &Path, name: &str, text: &str) -> Program {
    let path = folder.join(name);
    script(&path, text);
    Program::at(path)
}

pub fn hooked(make: Make) -> Hook {
    let folder = tempfile::tempdir().unwrap();
    let sdk = Sdk::with(program(folder.path(), "adb", ADB), None);
    let xcrun = program(folder.path(), "xcrun", XCRUN);
    let lookout = Lookout::with(Some(sdk), Some(xcrun));
    let serial = match make {
        Make::Android => SERIAL,
        Make::Iphone => UDID,
    };
    let cable = ByCable::to(&lookout, make, serial).unwrap();
    Hook { folder, cable }
}

impl Hook {
    pub fn said(&self) -> Vec<String> {
        let said = std::fs::read_to_string(self.folder.path().join("said"));
        let said = said.unwrap_or_default();
        said.lines().map(str::to_owned).collect()
    }
}

#[test]
fn an_android_phone_gets_and_loses_only_the_debug_app() {
    let hook = hooked(Make::Android);
    hook.cable
        .installs(Path::new("/work/app-debug.apk"))
        .unwrap();
    hook.cable.clears(SHOP).unwrap();
    hook.cable.removes(SHOP).unwrap();
    let does = [
        "install -r /work/app-debug.apk",
        "shell pm clear",
        "uninstall",
    ];
    for deed in does {
        let is_it = |line: &String| line.starts_with(&format!("-s {SERIAL} {deed}"));
        assert!(hook.said().iter().any(is_it), "{deed}: {:?}", hook.said());
    }
    let broken = hook.cable.installs(Path::new("/work/broken.apk"));
    let broken = broken.unwrap_err().to_string();
    assert!(broken.contains("VERSION_DOWNGRADE"), "{broken}");

    let other = hooked(Make::Android);
    for refused in [
        other.cable.removes("com.whatsapp"),
        other.cable.clears("com.whatsapp"),
        other.cable.log("com.whatsapp").map(drop),
        other.cable.removes("com.a; reboot"),
    ] {
        assert!(refused.is_err());
    }
    let said = other.said().join("\n");
    assert!(
        !said.contains("uninstall") && !said.contains("clear"),
        "{said}"
    );
    assert!(
        !said.contains("logcat") && !said.contains("reboot"),
        "{said}"
    );
}

#[test]
fn the_log_holds_the_crashes_and_the_lines_of_the_app() {
    let hook = hooked(Make::Android);
    let entries = hook.cable.log(SHOP).unwrap();
    let told: Vec<String> = entries.iter().map(|entry| entry.told()).collect();
    assert!(told[0].contains("FATAL EXCEPTION") && entries[0].is_a_crash);
    assert!(
        told.last().unwrap().ends_with("Cart cart opened"),
        "{told:?}"
    );
}

fn looks_for_the_shop() -> String {
    format!("devicectl device info apps --device {UDID} --bundle-id {SHOP}")
}

#[test]
fn an_app_from_the_store_on_an_iphone_is_not_touched() {
    let hook = hooked(Make::Iphone);
    let (cable, mac) = (&hook.cable, Path::new("/tmp/key"));
    for app in ["com.whatsapp", "com.not.there"] {
        for refused in [
            cable.opens(app, "https://wa.me/7"),
            cable.gets(app, "Documents/key", mac),
            cable.puts(app, mac, "Documents/key"),
            cable.removes(app),
        ] {
            let why = refused.unwrap_err().to_string();
            assert!(why.contains("an app a developer put there"), "{why}");
        }
    }
    let said = hook.said();
    let only_looked = said.iter().all(|line| line.contains("device info apps"));
    assert!(only_looked, "{said:?}");
}

#[test]
fn an_iphone_is_reached_through_devicectl() {
    let hook = hooked(Make::Iphone);
    hook.cable.installs(Path::new("/work/Runner.app")).unwrap();
    hook.cable.removes(SHOP).unwrap();
    assert_eq!(
        hook.said(),
        [
            format!("devicectl device install app --device {UDID} /work/Runner.app"),
            looks_for_the_shop(),
            format!("devicectl device uninstall app --device {UDID} {SHOP}"),
        ]
    );
    assert!(hook.cable.clears(SHOP).is_err());
    assert!(hook.cable.log(SHOP).is_err());
    assert!(hook.cable.removes("--all").is_err());
    assert_eq!(hook.said().len(), 3, "nothing more was asked");
}

#[test]
fn links_files_permissions_and_films_go_through_adb() {
    let hook = hooked(Make::Android);
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("cart.db");
    let cable = &hook.cable;
    cable.opens(SHOP, "shop://cart/7?a=b&c=$HOME").unwrap();
    assert!(cable.opens(SHOP, "shop://lost").is_err());
    let camera = "android.permission.CAMERA";
    cable.permits(SHOP, camera, true).unwrap();
    cable.permits(SHOP, camera, false).unwrap();
    assert!(
        cable
            .permits(SHOP, "android.permission.DENIED", true)
            .is_err()
    );
    cable.gets(SHOP, "files/cart.db", &to).unwrap();
    assert_eq!(std::fs::read_to_string(&to).unwrap(), "cart");
    assert!(cable.gets(SHOP, "files/missing", &to).is_err());
    cable.puts(SHOP, &to, "files/my cart.db").unwrap();
    let film = folder.path().join("a.mp4");
    cable.films(3, &film).unwrap();
    assert!(film.exists());
    let said = hook.said().join("\n");
    for words in [
        "am start -a android.intent.action.VIEW -d 'shop://cart/7?a=b&c=$HOME' -p com.example.shop",
        "shell pm grant com.example.shop android.permission.CAMERA",
        "shell pm revoke com.example.shop android.permission.CAMERA",
        "exec-out run-as com.example.shop cat 'files/cart.db'",
        "run-as com.example.shop cp /data/local/tmp/usta-file 'files/my cart.db'",
        "shell rm -f /data/local/tmp/usta-file",
        "shell screenrecord --time-limit 3 /data/local/tmp/usta-film.mp4",
        "shell rm -f /data/local/tmp/usta-film.mp4",
    ] {
        assert!(said.contains(words), "{words} in {said}");
    }
    let other = "com.whatsapp";
    for refused in [
        cable.opens(other, "https://wa.me/7"),
        cable.gets(other, "files/key", &to),
        cable.puts(other, &to, "files/key"),
        cable.permits(other, camera, true),
    ] {
        assert!(refused.is_err());
    }
    let said = hook.said().join("\n");
    assert!(!said.contains("run-as com.whatsapp") && !said.contains("wa.me"));
}

#[test]
fn links_and_files_of_an_iphone_go_through_devicectl() {
    let hook = hooked(Make::Iphone);
    let cable = &hook.cable;
    let mac = Path::new("/tmp/cart.db");
    cable.opens(SHOP, "shop://cart/7").unwrap();
    cable.gets(SHOP, "Documents/cart.db", mac).unwrap();
    cable.puts(SHOP, mac, "Documents/cart.db").unwrap();
    let of = format!("--device {UDID}");
    let place = format!("--domain-type appDataContainer --domain-identifier {SHOP}");
    assert_eq!(
        hook.said(),
        [
            looks_for_the_shop(),
            format!("devicectl device process launch {of} --payload-url shop://cart/7 {SHOP}"),
            looks_for_the_shop(),
            format!(
                "devicectl device copy from {of} {place} --source Documents/cart.db \
                 --destination /tmp/cart.db"
            ),
            looks_for_the_shop(),
            format!(
                "devicectl device copy to {of} {place} --source /tmp/cart.db --destination \
                 Documents/cart.db"
            ),
        ]
    );
    assert!(cable.permits(SHOP, "camera", true).is_err());
    assert!(cable.films(3, mac).is_err());
}

#[test]
fn a_phone_over_the_air_is_reached_like_one_on_a_cable() {
    let folder = tempfile::tempdir().unwrap();
    let sdk = Sdk::with(program(folder.path(), "adb", ADB), None);
    let lookout = Lookout::with(Some(sdk), None);
    let over_tls = "adb-R58N12ABCDE-x1Y2._adb-tls-connect._tcp";
    for serial in ["192.168.1.20:5555", over_tls] {
        let cable = ByCable::to(&lookout, Make::Android, serial).unwrap();
        cable.clears(SHOP).unwrap();
        let said = std::fs::read_to_string(folder.path().join("said")).unwrap();
        assert!(
            said.contains(&format!("-s {serial} shell pm clear")),
            "{said}"
        );
    }
    assert!(ByCable::to(&lookout, Make::Android, "emulator-5554").is_err());
}
