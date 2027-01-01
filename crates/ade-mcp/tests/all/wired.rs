use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use ade_core::{EventBus, SessionId};
use ade_devices::android::Sdk;
use ade_devices::phones::Lookout;
use ade_devices::{Device, DeviceError, Program};
use ade_mcp::{Listed, Machine, ThisMac, Toolbox};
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
  *mFocusedApp)
    echo "mCurrentFocus=Window{2 u0 com.example.shop/com.example.shop.Main}"
    echo "mFocusedApp=ActivityRecord{1 u0 com.example.shop/.Main t1}" ;;
  *"uiautomator dump /dev/tty") cat "$(dirname "$0")/dump" ;;
  *"screencap -p") exit 1 ;;
esac
"#;
const XCRUN: &str = r#"#!/bin/sh
for last in "$@"; do :; done
cp "$(dirname "$0")/iphones" "$last"
"#;
const HELPER: &str = r#"#!/bin/sh
echo "$*" >> "$(dirname "$0")/helper.log"
while letter=$(dd bs=1 count=1 2>/dev/null); [ -n "$letter" ]; do
  [ "$letter" = p ] || cat "$(dirname "$0")/shot"
done
"#;
const LISTED: &str = "List of devices attached\n\
    R58N12ABCDE device usb:1-1 product:beyond1 model:SM_G973F device:beyond1 transport_id:3\n\
    0a388e93 unauthorized usb:1-2 transport_id:5\n";

struct Bench {
    home: TempDir,
    toolbox: Toolbox,
    session: SessionId,
}

fn a_shot() -> Vec<u8> {
    let (width, height): (u32, u32) = (90, 195);
    let length = width * 4 * height;
    let head = [1, width, height, width * 4, length];
    let mut bytes: Vec<u8> = head.into_iter().flat_map(u32::to_le_bytes).collect();
    bytes.resize(bytes.len() + length as usize, 120);
    bytes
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
        std::fs::write(folder.join("shot"), a_shot()).unwrap();
        let lookout = Lookout::with(Some(sdk), Some(program(folder, "xcrun", XCRUN)))
            .screened_by(program(folder, "helper", HELPER));
        let machine: Arc<dyn Machine> = Arc::new(ThisMac::default().seeing_phones_by(lookout));
        Self {
            toolbox: Toolbox::on(EventBus::new(256), folder, machine),
            home,
            session: SessionId::new(),
        }
    }

    fn asks(&self, tool: &str, arguments: serde_json::Value) -> Result<String, String> {
        self.asks_as(self.session, tool, arguments)
    }

    fn asks_as(
        &self,
        session: SessionId,
        tool: &str,
        arguments: serde_json::Value,
    ) -> Result<String, String> {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let reply = runtime.block_on(self.toolbox.call(session, tool, arguments));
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
    assert!(iphone.ends_with("The person has to choose it in Preview first."));
    assert_eq!(bench.calls(), "devices -l\n", "listing changes nothing");
}

#[test]
fn an_agent_uses_a_phone_only_after_the_person_chose_it() {
    let bench = Bench::open();
    let refused = bench.asks("device_start", json!({ "device": PHONE }));
    assert!(refused.unwrap_err().contains("choose it in Preview first"));
    let iphone = bench.asks("device_start", json!({ "device": IPHONE }));
    assert!(iphone.unwrap_err().contains("choose it in Preview first"));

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
    bench.toolbox.take_the_phone_back(&[bench.session], PHONE);
    assert!(bench.toolbox.viewport(bench.session).screens().is_empty());
    let again = bench.asks("device_start", json!({ "device": PHONE }));
    assert!(again.is_err(), "the person took the phone back");
}

#[test]
fn a_phone_chosen_in_one_session_stays_closed_to_the_others() {
    let bench = Bench::open();
    let other = SessionId::new();
    bench.toolbox.lend_a_phone(bench.session, PHONE).unwrap();

    let start = json!({ "device": PHONE });
    let refused = bench.asks_as(other, "device_start", start.clone());
    assert!(refused.unwrap_err().contains("choose it in Preview first"));
    let listed = bench.asks_as(other, "list_devices", json!({})).unwrap();
    let line = listed.lines().find(|line| line.starts_with(PHONE)).unwrap();
    assert!(line.contains("(not available)"), "{line}");

    bench.toolbox.lend_a_phone(other, PHONE).unwrap();
    bench.toolbox.take_the_phone_back(&[bench.session], PHONE);
    assert!(bench.asks("device_start", start.clone()).is_err());
    bench.asks_as(other, "device_start", start).unwrap();
}

#[derive(Default)]
struct NothingComes {
    doors: Mutex<Vec<&'static str>>,
}

impl Machine for NothingComes {
    fn list(&self) -> Vec<Listed> {
        Vec::new()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        Err(DeviceError::Refused("the cable is out".to_owned()))
    }

    fn lets_in(&self, _: SessionId, _: &str) {
        self.doors.lock().unwrap().push("open");
    }

    fn shuts_out(&self, _: SessionId, _: &str) {
        self.doors.lock().unwrap().push("shut");
    }
}

#[test]
fn a_phone_that_did_not_come_is_not_left_open() {
    let home = tempfile::tempdir().unwrap();
    let machine = Arc::new(NothingComes::default());
    let toolbox = Toolbox::on(EventBus::new(16), home.path(), Arc::clone(&machine) as _);
    assert!(toolbox.lend_a_phone(SessionId::new(), PHONE).is_err());
    assert_eq!(*machine.doors.lock().unwrap(), ["open", "shut"]);
}

#[test]
fn a_chosen_iphone_shows_its_screen_to_the_person_and_not_to_the_agent() {
    let bench = Bench::open();
    let toolbox = &bench.toolbox;
    toolbox.open_the_way_to_a_phone(bench.session, IPHONE);
    toolbox.hand_over(bench.session, IPHONE).unwrap();
    let screens = toolbox.viewport(bench.session).screens();
    let [screen] = screens.as_slice() else {
        panic!("{} screens", screens.len());
    };
    assert!(screen.is_only_shown());
    assert_eq!((screen.id(), screen.platform()), (IPHONE, "ios"));
    assert_eq!(screen.name(), "Aisha's iPhone");

    let still = screen.keeps_a_still().unwrap();
    let captures = bench.home.path().join("captures");
    let of_the_session = captures.join(bench.session.to_string());
    assert!(std::path::Path::new(&still).starts_with(of_the_session));
    assert!(still.ends_with("-still.png"), "{still}");
    let kept = image::load_from_memory(&std::fs::read(&still).unwrap()).unwrap();
    assert_eq!((kept.width(), kept.height()), (90, 195));

    let nothing = bench.asks("get_accessibility_tree", json!({}));
    assert!(nothing.unwrap_err().contains("No device is started"));
    let start = bench.asks("device_start", json!({ "device": IPHONE }));
    assert!(start.unwrap_err().contains("for the person alone"));
    let named = json!({ "device": IPHONE, "x": 5, "y": 5, "look": false });
    assert!(
        bench
            .asks("device_tap", named)
            .unwrap_err()
            .contains("for the person alone")
    );
    for tool in ["device_stop", "verify_begin"] {
        let asked = bench.asks(tool, json!({ "device": IPHONE, "name": "the cart" }));
        assert!(
            asked.unwrap_err().contains("for the person alone"),
            "{tool}"
        );
    }
    assert_eq!(toolbox.viewport(bench.session).screens().len(), 1);
    assert!(bench.line_of(IPHONE).contains("(not available)"));

    toolbox.take_the_phone_back(&[bench.session], IPHONE);
    assert!(toolbox.viewport(bench.session).screens().is_empty());
    let again = toolbox.hand_over(bench.session, IPHONE);
    assert!(again.unwrap_err().contains("choose it in Preview first"));
}

#[test]
fn an_iphone_over_wifi_tells_why_it_has_no_picture_and_stays_open() {
    let bench = Bench::open();
    let over_wifi = IPHONES.replacen("\"wired\"", "\"localNetwork\"", 1);
    std::fs::write(bench.home.path().join("iphones"), over_wifi).unwrap();
    bench.toolbox.open_the_way_to_a_phone(bench.session, IPHONE);
    let why = bench.toolbox.hand_over(bench.session, IPHONE).unwrap_err();
    assert!(why.contains("only over a cable"), "{why}");
    let line = bench.line_of(IPHONE);
    assert!(line.contains("over Wi-Fi") && line.contains("use device_run"));
    assert!(!bench.home.path().join("helper.log").exists());
}
