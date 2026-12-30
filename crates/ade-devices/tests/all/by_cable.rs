use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ade_devices::android::Sdk;
use ade_devices::phones::{Lookout, Make};
use ade_devices::{ByCable, Program};
use tempfile::TempDir;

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
  *"pidof -s com.example.shop") echo 4242 ;;
  *"logcat -b crash"*)
    echo "12-30 10:00:00.000 E/AndroidRuntime( 4000): FATAL EXCEPTION: main"
    echo "12-30 10:00:00.001 E/AndroidRuntime( 4000): Process: com.example.shop, PID: 4000" ;;
  *"--pid=4242") echo "12-30 10:01:00.000 I/Cart    ( 4242): cart opened" ;;
esac
"#;
const XCRUN: &str = "#!/bin/sh\necho \"$*\" >> \"$(dirname \"$0\")/said\"\n";

pub struct Hook {
    folder: TempDir,
    pub cable: ByCable,
}

fn program(folder: &Path, name: &str, text: &str) -> Program {
    let path = folder.join(name);
    std::fs::write(&path, text).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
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

#[test]
fn an_iphone_is_reached_through_devicectl() {
    let hook = hooked(Make::Iphone);
    hook.cable.installs(Path::new("/work/Runner.app")).unwrap();
    hook.cable.removes(SHOP).unwrap();
    assert_eq!(
        hook.said(),
        [
            format!("devicectl device install app --device {UDID} /work/Runner.app"),
            format!("devicectl device uninstall app --device {UDID} {SHOP}"),
        ]
    );
    assert!(hook.cable.clears(SHOP).is_err());
    assert!(hook.cable.log(SHOP).is_err());
    assert!(hook.cable.removes("--all").is_err());
    assert_eq!(hook.said().len(), 2, "nothing more was asked");
}
