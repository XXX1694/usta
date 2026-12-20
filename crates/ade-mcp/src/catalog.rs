use serde_json::{Value, json};

pub const SERVER: &str = "usta";
pub const INSTRUCTIONS: &str = "Device tools of Usta. When the user asks to start, open or check \
an emulator, a simulator, a phone or an app on one, use only these tools: list_devices, then \
device_start, then open_app. The device then shows inside Usta's Preview panel. Never start an \
emulator or the Simulator app from the shell (open -a Simulator, emulator -avd, xcrun simctl \
boot, flutter emulators --launch): Usta refuses such commands. Install your own build on the \
started device with adb -s <serial> install or xcrun simctl install <udid>. If list_devices says \
a platform is missing, tell the user what to install instead of opening a window. Several \
devices can run at once and show side by side: start each with device_start and pass device to \
a tool to say which one it acts on. Read the screen with \
get_accessibility_tree and act on an element by the reference in square brackets. Do not \
navigate by screenshots: device_screenshot works only right after a failed verify_check (reason \
failure_capture) and once after verify_finish when every check passed (reason \
final_design_review). A verification run is verify_begin, then verify_check for each thing you \
checked, then verify_finish.";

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
pub const VERIFY_BEGIN: &str = "verify_begin";
pub const VERIFY_CHECK: &str = "verify_check";
pub const VERIFY_FINISH: &str = "verify_finish";
pub const DEVICE_SCREENSHOT: &str = "device_screenshot";
pub const WEB_CONSOLE: &str = "web_console";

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

const ON_DEVICE: [&str; 10] = [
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
    }
    entries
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
            "List what can be driven on this machine (web, Android emulators, iOS simulators) \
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
            "Press one key.",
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
            VERIFY_BEGIN,
            "Begin a verification run. Earlier results are cleared.",
            json!({ "name": text("What is being verified.") }),
            &["name"],
        ),
        entry(
            VERIFY_CHECK,
            "Report one check of the run. A failed check allows one device_screenshot with the \
             reason failure_capture.",
            json!({
                "name": text("What was checked."),
                "passed": { "type": "boolean" },
                "detail": text("What was seen."),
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
    ]
}
