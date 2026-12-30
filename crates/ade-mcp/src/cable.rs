use serde_json::{Value, json};

use crate::catalog::Entry;

pub const DEVICE_LOGS: &str = "device_logs";
pub const DEVICE_INSTALL: &str = "device_install";
pub const DEVICE_RUN: &str = "device_run";
pub const DEVICE_APP: &str = "device_app";

pub(crate) const INSTRUCTIONS: &str = "A phone on a cable or in the same Wi-Fi belongs to a \
person and is used only after the person chose it in Preview. Reach it with device_start, never \
from the shell: Usta refuses adb, fastboot, devicectl, flutter run and gradlew install there. \
device_run puts the project on the phone, device_install a build of it, device_logs reads the log \
of its app, device_app removes the app or erases its data. Usta shows the person what each of \
them would do and waits for a yes: say in the chat why you need it, and after a no do not ask \
again. Only the app of this project may be used on a phone.";

const WHICH: &str = "The id of the phone from list_devices, android:<serial> or ios:<udid>. \
                     Default: the phone the person chose.";
const LEVELS: [&str; 4] = ["all", "info", "warning", "error"];

pub(crate) fn is_ours(tool: &str) -> bool {
    [DEVICE_LOGS, DEVICE_INSTALL, DEVICE_RUN, DEVICE_APP].contains(&tool)
}

fn entry(name: &'static str, about: &'static str, properties: Value, required: &[&str]) -> Entry {
    let mut input = json!({ "type": "object", "properties": properties, "required": required });
    input["properties"]["device"] = json!({ "type": "string", "description": WHICH });
    Entry { name, about, input }
}

pub(crate) fn entries() -> Vec<Entry> {
    let text = |about: &str| json!({ "type": "string", "description": about });
    vec![
        entry(
            DEVICE_LOGS,
            "Read the log of the app of this project on a phone, its crashes included. Nothing \
             of other apps is read.",
            json!({
                "level": {
                    "type": "string",
                    "enum": LEVELS,
                    "description": "The least level. Crashes are always told. Default: all.",
                },
                "contains": text("Only lines with these words."),
                "lines": { "type": "integer", "description": "The last lines, 1 to 400. \
                                                             Default: 100." },
            }),
            &[],
        ),
        entry(
            DEVICE_INSTALL,
            "Install a debug build of this project on a phone. The person confirms it. Build it \
             first; the data of the app stays.",
            json!({
                "file": text(
                    "The .apk, or the .app for an iPhone, inside this project. Default: the \
                     debug build where Flutter, Gradle or Xcode puts it.",
                ),
            }),
            &[],
        ),
        entry(
            DEVICE_RUN,
            "Build this project and run it on a phone in the Run tab of Usta, as if the person \
             pressed Run. The person confirms it. Returns once it has begun: read how it goes \
             with device_logs.",
            json!({}),
            &[],
        ),
        entry(
            DEVICE_APP,
            "Change what the app of this project has on a phone. The person confirms each call.",
            json!({
                "do": {
                    "type": "string",
                    "enum": ["remove", "clear_data"],
                    "description": "remove: uninstall the app with its data. clear_data: erase \
                                    its data and leave it installed, Android only.",
                },
            }),
            &["do"],
        ),
    ]
}
