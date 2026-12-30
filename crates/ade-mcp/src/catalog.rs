use serde_json::{Value, json};

use crate::{drawing, rule};

pub const SERVER: &str = "usta";
pub const INSTRUCTIONS: &str = "Device tools of Usta. When the user asks to start, open or check \
an emulator, a simulator, a phone or an app on one, use only these tools: list_devices, then \
device_start, then open_app. The device then shows inside Usta's Preview panel. Never start an \
emulator or the Simulator app from the shell (open -a Simulator, emulator -avd, xcrun simctl \
boot, flutter emulators --launch): Usta refuses such commands. Install your own build on the \
started device with adb -s <serial> install or xcrun simctl install <udid>. If list_devices says \
a platform is missing, tell the user what to install instead of opening a window. Several \
devices can run at once and show side by side: start each with device_start and pass device to \
a tool to say which one it acts on. Act on an element by \
the reference in square brackets. Every press (device_tap, device_type, device_key, device_swipe, \
open_app) waits until the screen is quiet and answers with what changed on it, or with the whole \
new screen: go on from that answer, do not call get_accessibility_tree after a press. References \
of elements that are still there keep working. When you know the way \
through a screen or a form, do not press one by one: send the whole way as one list with \
device_steps, it is many times faster. Look once, plan, send the list; single presses are for \
finding out what you do not know yet. Do not navigate by screenshots: device_screenshot works only right after a failed verify_check (reason \
failure_capture) and once after verify_finish when every check passed (reason \
final_design_review). A verification run is verify_begin, then verify_check for each thing you \
checked, then verify_finish. A finished run can be kept with scenario_save and repeated on several \
devices without you: scenario_run returns at once, scenario_result tells how it went.";

pub const REPORT_PROGRESS: &str = "report_progress";
pub const LIST_DEVICES: &str = "list_devices";
pub const DEVICE_START: &str = "device_start";
pub const DEVICE_STOP: &str = "device_stop";
pub const OPEN_APP: &str = "open_app";
pub const GET_TREE: &str = "get_accessibility_tree";
pub const DEVICE_TAP: &str = "device_tap";
pub const DEVICE_TYPE: &str = "device_type";
pub const DEVICE_KEY: &str = "device_key";
pub const DEVICE_SWIPE: &str = "device_swipe";
pub const DEVICE_STEPS: &str = "device_steps";
pub const VERIFY_BEGIN: &str = "verify_begin";
pub const VERIFY_CHECK: &str = "verify_check";
pub const VERIFY_FINISH: &str = "verify_finish";
pub const DEVICE_SCREENSHOT: &str = "device_screenshot";
pub const WEB_CONSOLE: &str = "web_console";
pub const SCENARIO_SAVE: &str = "scenario_save";
pub const SCENARIO_LIST: &str = "scenario_list";
pub const SCENARIO_RUN: &str = "scenario_run";
pub const SCENARIO_RESULT: &str = "scenario_result";
pub const SCENARIO_STOP: &str = "scenario_stop";

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: &'static str,
    pub about: &'static str,
    pub input: Value,
}

fn entry(name: &'static str, about: &'static str, properties: Value, required: &[&str]) -> Entry {
    Entry {
        name,
        about,
        input: json!({ "type": "object", "properties": properties, "required": required }),
    }
}

pub fn as_sent() -> Vec<String> {
    let entries = entries().into_iter();
    let sent = entries.map(|entry| {
        json!({
            "name": format!("mcp__{SERVER}__{}", entry.name),
            "description": entry.about,
            "input_schema": entry.input,
        })
    });
    sent.map(|tool| tool.to_string()).collect()
}

const ON_DEVICE: [&str; 11] = [
    DEVICE_STEPS,
    DEVICE_STOP,
    OPEN_APP,
    GET_TREE,
    DEVICE_TAP,
    DEVICE_TYPE,
    DEVICE_KEY,
    DEVICE_SWIPE,
    DEVICE_SCREENSHOT,
    WEB_CONSOLE,
    VERIFY_BEGIN,
];
const ANSWERS: [&str; 5] = [OPEN_APP, DEVICE_TAP, DEVICE_TYPE, DEVICE_KEY, DEVICE_SWIPE];
const LOOK: &str = "false: answer at once, without the new screen. Default: true.";
const WHICH: &str = "Which started device: its id from device_start, or web, android or ios when \
                     only one of that kind is started. Default: the device started or chosen \
                     last.";

pub fn entries() -> Vec<Entry> {
    let mut entries = listed();
    for entry in entries
        .iter_mut()
        .filter(|entry| ON_DEVICE.contains(&entry.name))
    {
        entry.input["properties"]["device"] = json!({ "type": "string", "description": WHICH });
        if ANSWERS.contains(&entry.name) {
            entry.input["properties"]["look"] = json!({ "type": "boolean", "description": LOOK });
        }
    }
    entries.extend(drawing::entries());
    entries.push(rule::entry());
    entries
}

fn target() -> Value {
    json!({ "type": ["string", "object"] })
}

fn listed() -> Vec<Entry> {
    let text = |about: &str| json!({ "type": "string", "description": about });
    let whole = |about: &str| json!({ "type": "integer", "description": about });
    vec![
        entry(
            REPORT_PROGRESS,
            "Tell the user in one plain sentence what you are doing or have finished.",
            json!({
                "summary": text("One sentence in plain language."),
                "done": whole("How many steps are finished."),
                "total": whole("How many steps there are."),
            }),
            &["summary"],
        ),
        entry(
            LIST_DEVICES,
            "List what can be driven on this machine (web, Android emulators, iOS simulators, phones) \
             and what is missing.",
            json!({}),
            &[],
        ),
        entry(
            DEVICE_START,
            "Start a device for this session: web, android:<avd or serial>, ios:<udid>. \
             Devices started earlier keep running side by side in Usta's Preview; the new one \
             becomes the device the other tools act on.",
            json!({ "device": text("An id from list_devices. Default: web.") }),
            &[],
        ),
        entry(
            DEVICE_STOP,
            "Stop one of this session's devices: the one named, or the one the tools act on now.",
            json!({}),
            &[],
        ),
        entry(
            OPEN_APP,
            "Open a web address (http or https), an Android package or activity, or an iOS \
             bundle id on the device. Starts the web device when none is started and the target \
             is a web address.",
            json!({ "target": text("Address, package, activity or bundle id.") }),
            &["target"],
        ),
        entry(
            GET_TREE,
            "Read the screen as an accessibility outline: one line per element with its role, \
             name, value, state and a reference in square brackets.",
            json!({ "format": { "type": "string", "enum": ["outline", "json"] } }),
            &[],
        ),
        entry(
            DEVICE_TAP,
            "Tap an element by its reference, or a point.",
            json!({
                "ref": text("Reference from get_accessibility_tree, for example e25."),
                "x": whole("Across, when there is no reference."),
                "y": whole("Down, when there is no reference."),
            }),
            &[],
        ),
        entry(
            DEVICE_TYPE,
            "Type text into the focused field, or into the element with the given reference.",
            json!({
                "text": text("What to type."),
                "ref": text("The field to type into."),
            }),
            &["text"],
        ),
        entry(
            DEVICE_KEY,
            "Press one key. On an iPhone or iPad back is a swipe from the left edge.",
            json!({ "key": {
                "type": "string",
                "enum": ["enter", "tab", "escape", "backspace", "back", "home"],
            } }),
            &["key"],
        ),
        entry(
            DEVICE_SWIPE,
            "Swipe or scroll from one point to another.",
            json!({
                "from_x": whole("Start, across."),
                "from_y": whole("Start, down."),
                "to_x": whole("End, across."),
                "to_y": whole("End, down."),
            }),
            &["from_x", "from_y", "to_x", "to_y"],
        ),
        entry(
            DEVICE_STEPS,
            "Play a list of up to 25 steps on one device in one call: the fast way to go through \
             screens, fill a form or test something. Each step waits for its target to appear and \
             for the screen to be quiet, so no waits are needed between them. It stops at the \
             first step that fails and says why; the answer has the screen at the end. A target is \
             the name of an element (\"Sign in\"), a reference (\"e12\") or {\"role\": \
             \"button\", \"name\": \"Save\", \"nth\": 2}, and may be on a screen that \
             an earlier step opens. A list that passed can be kept with scenario_save.",
            json!({ "steps": {
                "type": "array",
                "maxItems": 25,
                "description": "In order. Each step does one thing: {\"open\": \"com.shop\"}, \
                                {\"tap\": \"Sign in\"}, {\"type\": \"Aigerim\", \"into\": \
                                \"Name\"}, {\"key\": \"enter\"}, {\"swipe\": \"up\", \"by\": 0.5}, \
                                {\"wait_for\": \"Orders\"}, {\"check\": \"It is saved\", \
                                \"there\": \"Saved\"}. A check takes there, gone, enabled or \
                                disabled with a target, or of with text or value.",
                "items": {
                    "type": "object",
                    "properties": {
                        "open": text("Address, package, activity or bundle id."),
                        "tap": target(),
                        "type": text("What to type."),
                        "into": target(),
                        "key": {
                            "type": "string",
                            "enum": ["enter", "tab", "escape", "backspace", "back", "home"],
                        },
                        "swipe": { "type": "string", "enum": ["up", "down", "left", "right"] },
                        "by": { "type": "number", "description": "Share of the screen, 0 to 1." },
                        "on": target(),
                        "wait_for": target(),
                        "check": text("What is checked, in words."),
                        "there": target(),
                        "gone": target(),
                        "enabled": target(),
                        "disabled": target(),
                        "of": target(),
                        "text": text("The name that of should have."),
                        "value": text("The value that of should have."),
                    },
                },
            } }),
            &["steps"],
        ),
        entry(
            VERIFY_BEGIN,
            "Begin a verification run. Earlier results are cleared.",
            json!({ "name": text("What is being verified.") }),
            &["name"],
        ),
        entry(
            VERIFY_CHECK,
            "Report one check of the run. A failed check allows one device_screenshot with the \
             reason failure_capture. Pass ref or gone, so that the check can be repeated by \
             scenario_run without you.",
            json!({
                "name": text("What was checked."),
                "passed": { "type": "boolean" },
                "detail": text("What was seen."),
                "ref": text("The element that proves it, from the last get_accessibility_tree."),
                "is": {
                    "type": "string",
                    "enum": ["there", "enabled", "disabled", "value"],
                    "description": "What is true of ref. Default: there. value: it has the value \
                                    it shows now.",
                },
                "gone": text("Instead of ref: the name of an element that must not be there."),
            }),
            &["name", "passed"],
        ),
        entry(
            VERIFY_FINISH,
            "End the run. When every check passed, one device_screenshot with the reason \
             final_design_review is allowed.",
            json!({}),
            &[],
        ),
        entry(
            DEVICE_SCREENSHOT,
            "Take a screenshot. Refused during navigation: read the screen with \
             get_accessibility_tree instead.",
            json!({ "reason": {
                "type": "string",
                "enum": ["failure_capture", "final_design_review"],
            } }),
            &["reason"],
        ),
        entry(
            WEB_CONSOLE,
            "Console errors, uncaught exceptions and failed requests of the web page since the \
             last call.",
            json!({}),
            &[],
        ),
        entry(
            SCENARIO_SAVE,
            "Keep the last finished verification run as a scenario in .ade/scenarios of the \
             project: from the last open_app to verify_finish. Passwords are never written down.",
            json!({
                "name": text("Default: the name given to verify_begin."),
                "about": text("One sentence about what it proves."),
                "apps": {
                    "type": "object",
                    "description": "What to open on other platforms, for example {\"ios\": \
                                    \"com.example.shop\", \"web\": \"http://localhost:5173\"}. \
                                    From the Android emulator this Mac is 10.0.2.2.",
                },
                "replace": { "type": "boolean" },
            }),
            &[],
        ),
        entry(
            SCENARIO_LIST,
            "The scenarios of this project and how many devices this Mac runs at once.",
            json!({}),
            &[],
        ),
        entry(
            SCENARIO_RUN,
            "Run a scenario on several devices and in several variants at once, without a model. \
             Returns the run's id at once. Every device is played once per variant.",
            json!({
                "name": text("From scenario_list."),
                "devices": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Ids from list_devices, for example web, ios:<udid>, \
                                    android:<avd>. They need not be started.",
                },
                "variants": {
                    "type": "array",
                    "description": "Default: one lane per device as it is. Everything changed is \
                                    put back.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "theme": { "type": "string", "enum": ["light", "dark"] },
                            "text_size": {
                                "type": "string",
                                "enum": ["small", "normal", "large", "huge"],
                            },
                            "language": text("For example ru or en-GB. Apps only on phones."),
                            "orientation": {
                                "type": "string",
                                "enum": ["portrait", "landscape"],
                            },
                        },
                    },
                },
                "values": {
                    "type": "object",
                    "description": "A value for each placeholder of the scenario, for example a \
                                    password. Never written down.",
                },
            }),
            &["name", "devices"],
        ),
        entry(
            SCENARIO_RESULT,
            "How a run went: per lane passed or where it failed and why, what differs between the \
             lanes, and the path of the report. Short text only.",
            json!({ "run": text("The id from scenario_run. Default: the last run.") }),
            &[],
        ),
        entry(
            SCENARIO_STOP,
            "Stop a run. Its devices get their settings back.",
            json!({ "run": text("The id from scenario_run.") }),
            &["run"],
        ),
    ]
}
