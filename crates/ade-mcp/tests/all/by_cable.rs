use std::path::Path;
use std::sync::{Arc, Mutex};

use ade_bridge::{Card, Stands, Tools};
use ade_core::{EventBus, SessionId};
use ade_devices::Program;
use ade_devices::android::Sdk;
use ade_devices::phones::Lookout;
use ade_mcp::{Asked, ThisMac, Toolbox, Workshop};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::script::script;

const PHONE: &str = "android:R58N12ABCDE";
pub const IPHONE: &str = "ios:00008120-000A1C2E3F40001E";
const ADB: &str = r#"#!/bin/sh
echo "$*" >> "$(dirname "$0")/said"
case "$*" in
  *"dumpsys package com.example.shop") echo "pkgFlags=[ DEBUGGABLE HAS_CODE ]" ;;
  *"pidof -s com.example.shop") echo 4242 ;;
  *"--pid=4242")
    echo "12-30 10:01:00.000 I/Cart    ( 4242): cart opened"
    echo "12-30 10:01:01.000 E/Cart    ( 4242): no such product" ;;
  *"exec-out run-as com.example.shop cat "*) printf cart ;;
  *" pull "*) for last in "$@"; do :; done; echo film > "$last" ;;
  *" install "*|*" uninstall "*|*"pm clear"*) echo Success ;;
esac
"#;
const XCRUN: &str = r#"#!/bin/sh
echo "$*" >> "$(dirname "$0")/said"
for last in "$@"; do :; done
case "$*" in
  *"info apps"*) cp "$(dirname "$0")/apps.json" "$last" ;;
esac
"#;
const BUILT: &str = "app/build/outputs/apk/debug/app-debug.apk";

pub struct Harbor {
    pub home: TempDir,
    pub project: TempDir,
    pub toolbox: Toolbox,
    pub session: SessionId,
}

fn program(folder: &Path, name: &str, text: &str) -> Program {
    let path = folder.join(name);
    script(&path, text);
    Program::at(path)
}

pub fn put(root: &Path, file: &str, text: &str) {
    let file = root.join(file);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

impl Harbor {
    pub fn open() -> Self {
        let (home, project) = (TempDir::new().unwrap(), TempDir::new().unwrap());
        let root = project.path();
        put(root, "settings.gradle", "include ':app'");
        put(root, "build.gradle", "");
        put(root, "gradlew", "");
        let build = "android { defaultConfig { applicationId \"com.example.shop\" } }";
        put(root, "app/build.gradle", build);
        let manifest = "<manifest package=\"com.example.shop\"/>";
        put(root, "app/src/main/AndroidManifest.xml", manifest);
        put(root, BUILT, "one");
        let sdk = Sdk::with(program(home.path(), "adb", ADB), None);
        let xcrun = program(home.path(), "xcrun", XCRUN);
        let lookout = Lookout::with(Some(sdk), Some(xcrun));
        let mac = ThisMac::default().seeing_phones_by(lookout);
        let toolbox = Toolbox::on(EventBus::new(64), home.path(), Arc::new(mac));
        let session = SessionId::new();
        toolbox.works_in(session, root);
        Self {
            home,
            project,
            toolbox,
            session,
        }
    }

    pub fn with_a_phone() -> Self {
        let harbor = Self::open();
        harbor
            .toolbox
            .open_the_way_to_a_phone(harbor.session, PHONE);
        harbor
    }

    pub fn asks(&self, tool: &str, arguments: Value) -> Result<String, String> {
        self.calls(tool, arguments, None)
    }

    pub fn calls(
        &self,
        tool: &str,
        arguments: Value,
        tool_use: Option<&str>,
    ) -> Result<String, String> {
        let reply = self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: tool.to_owned(),
            arguments,
            tool_use: tool_use.map(str::to_owned),
        });
        match reply.failed {
            true => Err(reply.text),
            false => Ok(reply.text),
        }
    }

    pub fn shows(&self, tool: &str, arguments: Value) -> String {
        let shown = self.toolbox.plan_of(self.session, tool, &arguments);
        shown.expect("nothing is shown to the person")
    }

    pub fn turns(&self, tool: &str, plan: &str, tool_use: Option<&str>, stands: Stands) -> bool {
        self.toolbox.stands(&Card {
            session: self.session,
            tool: tool.to_owned(),
            plan: plan.to_owned(),
            tool_use: tool_use.map(str::to_owned),
            stands,
        })
    }

    pub fn agrees(&self, tool: &str, arguments: Value) -> String {
        let plan = self.shows(tool, arguments);
        assert!(self.turns(tool, &plan, None, Stands::Shown), "{plan}");
        assert!(self.turns(tool, &plan, None, Stands::Allowed), "{plan}");
        plan
    }

    pub fn said(&self) -> String {
        std::fs::read_to_string(self.home.path().join("said")).unwrap_or_default()
    }
}

#[test]
fn every_deed_on_a_phone_waits_for_the_card_and_goes_once() {
    let harbor = Harbor::with_a_phone();
    for (tool, arguments, shown, done) in [
        (
            "device_install",
            json!({}),
            format!("Installs {BUILT}"),
            "install -r",
        ),
        (
            "device_app",
            json!({ "do": "clear_data" }),
            "Erases the data of com.example.shop".to_owned(),
            "pm clear com.example.shop",
        ),
        (
            "device_app",
            json!({ "do": "remove", "device": PHONE }),
            "Removes com.example.shop with its data".to_owned(),
            "uninstall com.example.shop",
        ),
        (
            "device_app",
            json!({ "do": "allow", "permission": "CAMERA" }),
            "Allows com.example.shop android.permission.CAMERA".to_owned(),
            "pm grant com.example.shop android.permission.CAMERA",
        ),
        (
            "device_app",
            json!({ "do": "forbid", "permission": "CAMERA" }),
            "Takes android.permission.CAMERA back from com.example.shop".to_owned(),
            "pm revoke com.example.shop android.permission.CAMERA",
        ),
        (
            "device_put",
            json!({ "file": "gradlew", "path": "files/a.txt" }),
            "Puts gradlew into com.example.shop as files/a.txt".to_owned(),
            "run-as com.example.shop cp",
        ),
        (
            "device_record",
            json!({ "seconds": 3 }),
            "Records the screen for 3 s".to_owned(),
            "screenrecord --time-limit 3",
        ),
    ] {
        let refused = harbor.asks(tool, arguments.clone()).unwrap_err();
        assert!(refused.contains("was not asked about this"), "{refused}");
        assert!(!harbor.said().contains(done), "{}", harbor.said());

        let card = harbor.agrees(tool, arguments.clone());
        assert!(card.starts_with("On R58N12ABCDE\n"), "{card}");
        assert!(card.contains(&shown), "{card}");
        assert!(!harbor.said().contains(done), "a card changes nothing");

        harbor.asks(tool, arguments.clone()).unwrap();
        assert!(harbor.said().contains(done), "{}", harbor.said());
        let again = harbor.asks(tool, arguments).unwrap_err();
        assert!(again.contains("was not asked about this"), "{again}");
    }
}

#[test]
fn only_what_the_person_saw_is_done() {
    let harbor = Harbor::with_a_phone();
    harbor.agrees("device_app", json!({ "do": "clear_data" }));
    let other = harbor.asks("device_app", json!({ "do": "remove" }));
    assert!(other.unwrap_err().contains("not what the person was shown"));

    harbor.agrees("device_install", json!({}));
    put(harbor.project.path(), BUILT, "another build");
    let other = harbor.asks("device_install", json!({}));
    assert!(other.unwrap_err().contains("not what the person was shown"));
    assert!(!harbor.said().contains("install"), "{}", harbor.said());
}

#[test]
fn a_build_from_outside_the_project_and_a_phone_nobody_chose_stay_out() {
    let harbor = Harbor::with_a_phone();
    let elsewhere = TempDir::new().unwrap();
    put(elsewhere.path(), "a.apk", "");
    let outside = elsewhere.path().join("a.apk");
    for (file, why) in [
        (outside.to_str().unwrap(), "not inside this project"),
        ("../a.apk", "There is no"),
        ("app/build.gradle", "is no .apk"),
    ] {
        let shown = harbor.shows("device_install", json!({ "file": file }));
        assert!(shown.contains(why), "{shown}");
        assert!(
            harbor
                .asks("device_install", json!({ "file": file }))
                .is_err()
        );
    }
    for (device, why) in [
        ("android:0a388e93", "choose it in Preview"),
        ("android:emulator-5554", "adb -s emulator-"),
    ] {
        let refused = harbor.asks("device_logs", json!({ "device": device }));
        assert!(refused.unwrap_err().contains(why), "{device}");
    }
    let nobody = Harbor::open().asks("device_logs", json!({}));
    assert!(nobody.unwrap_err().contains("has not chosen a phone"));
    assert!(harbor.said().is_empty(), "{}", harbor.said());
}

#[test]
fn an_agent_reads_only_the_log_of_the_app_of_this_project() {
    let harbor = Harbor::with_a_phone();
    let log = harbor.asks("device_logs", json!({})).unwrap();
    assert!(
        log.contains("cart opened") && log.contains("no such product"),
        "{log}"
    );
    let wrong = harbor.asks("device_logs", json!({ "level": "error" }));
    assert_eq!(wrong.unwrap(), "12-30 10:01:01.000 Cart no such product");
    let last = harbor.asks("device_logs", json!({ "lines": 1 })).unwrap();
    assert_eq!(last.lines().count(), 1);
    let none = harbor.asks("device_logs", json!({ "contains": "zebra" }));
    assert!(none.unwrap().contains("nothing that fits"));
}

#[test]
fn a_link_and_a_file_of_the_own_app_need_no_card_and_reach_no_other_app() {
    let harbor = Harbor::with_a_phone();
    let link = json!({ "link": "shop://cart/7" });
    harbor.asks("device_link", link).unwrap();
    assert!(
        harbor
            .said()
            .contains("-d 'shop://cart/7' -p com.example.shop")
    );
    let path = json!({ "path": "files/cart.db" });
    let copied = harbor.asks("device_get", path).unwrap();
    let place = copied
        .trim_start_matches("Copied to ")
        .trim_end_matches('.');
    assert!(Path::new(place).starts_with(harbor.home.path()), "{place}");
    assert_eq!(std::fs::read_to_string(place).unwrap(), "cart");
    let said = harbor.said();
    for (tool, arguments) in [
        ("device_get", json!({ "path": "/sdcard/DCIM/a.jpg" })),
        ("device_get", json!({ "path": "../com.whatsapp/files/key" })),
        ("device_link", json!({ "link": "file:///sdcard/a.html" })),
        ("device_app", json!({ "do": "erase_phone" })),
    ] {
        assert!(harbor.asks(tool, arguments.clone()).is_err(), "{arguments}");
    }
    assert_eq!(harbor.said(), said, "the phone was asked for nothing");
}

#[derive(Default)]
struct Shop {
    ran: Mutex<Vec<String>>,
}

impl Workshop for Shop {
    fn plans(&self, _: SessionId, phone: &str) -> Result<String, String> {
        Ok(format!("flutter run -d {phone}"))
    }

    fn runs(&self, _: SessionId, _: &str, line: &str) -> Result<(), String> {
        self.ran.lock().unwrap().push(line.to_owned());
        Ok(())
    }

    fn printed(&self, _: SessionId) -> Option<String> {
        Some("flutter: cart opened\nError: no such product\n".to_owned())
    }
}

#[test]
fn a_run_goes_through_the_window_and_an_iphone_tells_what_its_run_prints() {
    let harbor = Harbor::open();
    let toolbox = &harbor.toolbox;
    toolbox.open_the_way_to_a_phone(harbor.session, IPHONE);
    assert!(harbor.asks("device_run", json!({})).is_err(), "no window");
    let shop = Arc::new(Shop::default());
    toolbox.use_workshop(Arc::clone(&shop) as _);
    assert!(harbor.asks("device_run", json!({})).is_err());
    assert!(shop.ran.lock().unwrap().is_empty());

    let line = format!("flutter run -d {IPHONE}");
    assert!(harbor.agrees("device_run", json!({})).ends_with(&line));
    harbor.asks("device_run", json!({})).unwrap();
    assert_eq!(*shop.ran.lock().unwrap(), [line]);
    let log = harbor.asks("device_logs", json!({ "level": "error" }));
    assert_eq!(log.unwrap(), "Error: no such product");
}
