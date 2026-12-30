use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::Arc;

use ade_core::{EventBus, SessionId};
use ade_devices::Program;
use ade_devices::android::Sdk;
use ade_devices::phones::Lookout;
use ade_mcp::{Machine, ThisMac, Toolbox};
use serde_json::json;
use tempfile::TempDir;

const PHONE: &str = "android:R58N12ABCDE";
const LOCKED: &str = "android:0a388e93";
const IPHONE: &str = "ios:00008120-000A1C2E3F40001E";
const DUMP: &str = include_str!("../../../ade-devices/tests/fixtures/login_dump.xml");
const IPHONES: &str = include_str!("../../../ade-devices/tests/fixtures/devicectl_devices.json");
const ADB: &str = r#"#!/bin/sh
echo "$*" >> "$(dirname "$0")/adb.log"
case "$*" in
  "devices -l") cat "$(dirname "$0")/listed" ;;
  *"pm path com.example.shop") echo package:/data/app/base.apk ;;
  *"dumpsys package com.example.shop") echo "pkgFlags=[ DEBUGGABLE HAS_CODE ]" ;;
  *mFocusedApp) echo "mFocusedApp=ActivityRecord{1 u0 com.example.shop/.Main t1}" ;;
  *"uiautomator dump /dev/tty") cat "$(dirname "$0")/dump" ;;
  *"screencap -p") exit 1 ;;
esac
"#;
const XCRUN: &str = r#"#!/bin/sh
for last in "$@"; do :; done
cp "$(dirname "$0")/iphones" "$last"
"#;
const LISTED: &str = "List of devices attached\n\
    R58N12ABCDE device usb:1-1 product:beyond1 model:SM_G973F device:beyond1 transport_id:3\n\
    0a388e93 unauthorized usb:1-2 transport_id:5\n";

struct Bench {
    home: TempDir,
    toolbox: Toolbox,
    session: SessionId,
}

fn program(folder: &Path, name: &str, text: &str) -> Program {
    let path = folder.join(name);
    std::fs::write(&path, text).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    Program::at(path)
}

impl Bench {
    fn open() -> Self {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path();
        for (name, text) in [("listed", LISTED), ("dump", DUMP), ("iphones", IPHONES)] {
            std::fs::write(folder.join(name), text).unwrap();
        }
        let sdk = Sdk::with(program(folder, "adb", ADB), None);
        let lookout = Lookout::with(Some(sdk), Some(program(folder, "xcrun", XCRUN)));
        let machine: Arc<dyn Machine> = Arc::new(ThisMac::default().seeing_phones_by(lookout));
        Self {
            toolbox: Toolbox::on(EventBus::new(256), folder, machine),
            home,
            session: SessionId::new(),
        }
    }

    fn asks(&self, tool: &str, arguments: serde_json::Value) -> Result<String, String> {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let reply = runtime.block_on(self.toolbox.call(self.session, tool, arguments));
        match reply.failed {
            true => Err(reply.text),
            false => Ok(reply.text),
        }
    }

    fn line_of(&self, id: &str) -> String {
        let listed = self.asks("list_devices", json!({})).unwrap();
        let line = listed.lines().find(|line| line.starts_with(id));
        line.unwrap_or_else(|| panic!("no {id} in {listed}"))
            .to_owned()
    }

    fn calls(&self) -> String {
        std::fs::read_to_string(self.home.path().join("adb.log")).unwrap_or_default()
    }
}

#[test]
fn phones_are_listed_for_the_agent_with_what_can_be_done() {
    let bench = Bench::open();
    assert_eq!(
        bench.line_of(PHONE),
        "android:R58N12ABCDE (not available): SM G973F, a phone over the cable. The person has \
         to choose it in Preview first."
    );
    assert!(
        bench
            .line_of(LOCKED)
            .ends_with("Allow USB debugging on the phone.")
    );
    let iphone = bench.line_of(IPHONE);
    assert!(iphone.contains("Aisha's iPhone (iPhone 14 Pro Max, iOS 17.4.1), a phone over"));
    assert!(iphone.ends_with("Usta does not show its screen yet."));
    assert_eq!(bench.calls(), "devices -l\n", "listing changes nothing");
}

#[test]
fn an_agent_uses_a_phone_only_after_the_person_chose_it() {
    let bench = Bench::open();
    let refused = bench.asks("device_start", json!({ "device": PHONE }));
    assert!(refused.unwrap_err().contains("choose it in Preview first"));
    let iphone = bench.asks("device_start", json!({ "device": IPHONE }));
    assert!(iphone.unwrap_err().contains("does not show its screen yet"));

    bench.toolbox.lend_a_phone(bench.session, PHONE).unwrap();
    assert!(bench.line_of(PHONE).contains("(ready)"));
    bench
        .asks("device_start", json!({ "device": PHONE }))
        .unwrap();
    let open = json!({ "target": "com.example.shop", "look": false });
    bench.asks("open_app", open).unwrap();
    let tree = bench.asks("get_accessibility_tree", json!({})).unwrap();
    assert!(tree.contains("button \"Sign in\" [e13]"), "{tree}");
    let tap = json!({ "ref": "e13", "look": false });
    bench.asks("device_tap", tap).unwrap();
    assert!(bench.calls().contains("shell input tap 540 1166"));
    bench.asks("device_stop", json!({})).unwrap();
    for word in ["reboot", "emu kill", "uninstall", "pm clear", " install "] {
        assert!(!bench.calls().contains(word), "{word}");
    }

    bench
        .asks("device_start", json!({ "device": PHONE }))
        .unwrap();
    bench.toolbox.take_the_phone_back(PHONE);
    assert!(bench.toolbox.viewport(bench.session).screens().is_empty());
    let again = bench.asks("device_start", json!({ "device": PHONE }));
    assert!(again.is_err(), "the person took the phone back");
}
