use crate::toil::Toil;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tense {
    Asked,
    Running,
    Done,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Deed {
    pub tool: &'static str,
    pub step: &'static str,
    asked: &'static str,
    running: &'static str,
    done: &'static str,
    unnamed: &'static str,
}

const fn deed(
    (tool, step): (&'static str, &'static str),
    [asked, running, done]: [&'static str; 3],
    unnamed: &'static str,
) -> Deed {
    Deed {
        tool,
        step,
        asked,
        running,
        done,
        unnamed,
    }
}

const START: [&str; 3] = ["Start", "Starting", "Started"];
const STOP: [&str; 3] = ["Stop", "Stopping", "Stopped"];
const OPEN: [&str; 3] = ["Open", "Opening", "Opened"];
const READ: [&str; 3] = ["Read", "Reading", "Read"];
const TAP: [&str; 3] = ["Tap", "Tapping", "Tapped"];
const TYPE: [&str; 3] = ["Type", "Typing", "Typed"];
const PRESS: [&str; 3] = ["Press", "Pressing", "Pressed"];
const SWIPE: [&str; 3] = ["Swipe", "Swiping", "Swiped"];
const TAP_THROUGH: [&str; 3] = ["Tap through", "Tapping through", "Tapped through"];
const BEGIN: [&str; 3] = ["Begin to check", "Beginning to check", "Began to check"];
const CHECK: [&str; 3] = ["Check", "Checking", "Checked"];
const MISS: [&str; 3] = ["Check", "Checking", "Did not find"];
const FINISH: [&str; 3] = ["Finish", "Finishing", "Finished"];
const TAKE: [&str; 3] = ["Take", "Taking", "Took"];
const SAVE: [&str; 3] = ["Save", "Saving", "Saved"];
const LOOK_AT: [&str; 3] = ["Look at", "Looking at", "Looked at"];
const LOOK_FOR: [&str; 3] = ["Look for", "Looking for", "Looked for"];
const TELL: [&str; 3] = ["Tell", "Telling", "Told"];
const DRAW: [&str; 3] = ["Draw", "Drawing", "Drew"];
const USE: [&str; 3] = ["Use", "Using", "Used"];
const WATCH: [&str; 3] = ["Watch", "Watching", "Watched"];
const WRITE_TO: [&str; 3] = ["Write to", "Writing to", "Wrote to"];

pub const OURS: [Deed; 24] = [
    deed(("report_progress", ""), TELL, "how it goes"),
    deed(("list_devices", ""), LOOK_FOR, "devices"),
    deed(("device_start", "device_start"), START, "a device"),
    deed(("device_stop", "device_stop"), STOP, "the device"),
    deed(("open_app", "open_app"), OPEN, "an app"),
    deed(
        ("get_accessibility_tree", "read_screen"),
        READ,
        "the screen",
    ),
    deed(("device_tap", "tap"), TAP, "the screen"),
    deed(("device_type", "type"), TYPE, "text"),
    deed(("device_key", "key"), PRESS, "a key"),
    deed(("device_swipe", "swipe"), SWIPE, "the screen"),
    deed(("device_steps", "steps"), TAP_THROUGH, "the app"),
    deed(("verify_begin", "verify_begin"), BEGIN, "the app"),
    deed(("verify_check", "check_passed"), CHECK, "the screen"),
    deed(("verify_finish", "verify_finish"), FINISH, "the check"),
    deed(("device_screenshot", "screenshot"), TAKE, "a screenshot"),
    deed(("web_console", ""), READ, "the console"),
    deed(("scenario_save", ""), SAVE, "the scenario"),
    deed(("scenario_list", ""), LOOK_AT, "the scenarios"),
    deed(("scenario_run", "scenario_run"), START, "a scenario"),
    deed(("scenario_result", ""), LOOK_AT, "the result"),
    deed(("scenario_stop", ""), STOP, "the scenario"),
    deed(("draw_diagram", ""), DRAW, "a diagram"),
    deed(("draw_chart", ""), DRAW, "a chart"),
    deed(("draw_picture", ""), DRAW, "a picture"),
];

pub(super) const FAILED_CHECK: Deed = deed(("", "check_failed"), MISS, "it");

pub(super) const CLAUDES: [Deed; 9] = [
    deed(("WebFetch", ""), READ, "a page"),
    deed(("Skill", ""), USE, "a skill"),
    deed(("SlashCommand", ""), USE, "a command"),
    deed(("KillShell", ""), STOP, "a command"),
    deed(("TaskStop", ""), STOP, "a task"),
    deed(("BashOutput", ""), READ, "the output"),
    deed(("TaskOutput", ""), READ, "the output"),
    deed(("Monitor", ""), WATCH, "a command"),
    deed(("SendMessage", ""), WRITE_TO, "an agent"),
];

impl Deed {
    pub(super) fn toil(&self) -> Toil {
        match [self.asked, self.running, self.done] {
            READ | LOOK_AT | LOOK_FOR | OPEN => Toil::Reads,
            CHECK => Toil::Checks,
            WRITE_TO => Toil::Writes,
            _ => Toil::Thinks,
        }
    }

    pub fn verb(&self, tense: Tense) -> &'static str {
        match tense {
            Tense::Asked => self.asked,
            Tense::Running => self.running,
            Tense::Done => self.done,
        }
    }

    pub fn say(&self, tense: Tense, named: Option<&str>) -> String {
        let named = named.map(str::trim).filter(|named| !named.is_empty());
        format!("{} {}", self.verb(tense), named.unwrap_or(self.unnamed))
    }

    pub(super) fn does_now<'a>(&self, running: &'a str) -> Option<Option<&'a str>> {
        let named = running.strip_prefix(self.running)?.strip_prefix(' ')?;
        Some((named != self.unnamed).then_some(named))
    }

    pub(super) fn named_in<'a>(&self, said: &'a str) -> Option<&'a str> {
        [self.running, self.done, self.asked]
            .into_iter()
            .find_map(|verb| said.strip_prefix(verb)?.strip_prefix(' '))
    }
}
