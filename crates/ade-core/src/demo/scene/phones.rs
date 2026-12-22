use super::beat::{Beat, Call, Cue, Move, Role, Who};
use super::cast::HARBOR;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const ASKED: &str = "Check sign-in on both phones, the iPhone 17 Pro and the Pixel 9 Pro. Change nothing, and tell me at the end in one table.";
const OPENING: &str =
    "On the iPhone it works: sign-in, the list of trips and the way back. Now the Pixel.";
const SLOW: &str = "The Pixel is still busy with its start and shows a question of the system. I answer Wait and go on.";
const REPORT: &str = "Both phones sign in.\n\n| Phone | Sign-in | Steps |\n| - | - | - |\n| iPhone 17 Pro | works | 6 |\n| Pixel 9 Pro | works | 7 |";

const fn called(tool: &'static str, target: &'static str) -> Step {
    Step::Tool {
        tool,
        target,
        output: "Done.",
        millis: 1_000,
        tokens: 300,
    }
}

const fn told(platform: &'static str, action: &'static str, detail: &'static str) -> Step {
    Step::Device {
        platform,
        action,
        detail,
    }
}

const ADB: Step = Step::Shell {
    command: "adb devices -l",
    output: "emulator-5554  device  model:Pixel_9_Pro",
    exit_code: 0,
    millis: 1_000,
};
const READS_THE_PIXEL: Step = called("usta: get_accessibility_tree", "the screen of Pixel 9 Pro");
const TYPES_THE_EMAIL: Step = called("usta: device_type", "into Email on Pixel 9 Pro");
const TAPS_SIGN_IN: Step = called("usta: device_tap", "Sign in on Pixel 9 Pro");

pub(super) const ROLE: Role = Role {
    key: 0x0f0e_0002,
    project: HARBOR,
    title: "Sign-in on both phones",
    prompt: ASKED,
    branch: "main",
    orchestrates: false,
    status: AgentStatus::Working,
    gate: GateStatus::NotRun,
    activity: Some("Opening Harbor on Pixel 9 Pro"),
    context: 18_600,
    began: 420,
    turn: 104,
    beats: &[
        Beat::Prompt(ASKED),
        Beat::Play(&[
            called("memory: memory_list", ""),
            called("memory: memory_read", "/notes/harbor.md"),
            called("usta: list_devices", ""),
            called("usta: device_start", "iPhone 17 Pro"),
            told("ios", "device_start", "iPhone 17 Pro"),
            called("usta: device_start", "Pixel 9 Pro"),
            told("android", "device_start", "Pixel 9 Pro"),
            called("usta: open_app", "Harbor on iPhone 17 Pro"),
            told("ios", "open_app", "Harbor"),
            called("usta: device_steps", "Harbor on iPhone 17 Pro"),
            told("ios", "steps", "Harbor, 6 of 6 steps"),
            ADB,
            Step::Say(OPENING),
            called("usta: open_app", "Harbor on Pixel 9 Pro"),
            told("android", "open_app", "Harbor"),
            called("usta: get_accessibility_tree", "the screen of Pixel 9 Pro"),
            told("android", "read_screen", ""),
            called("usta: device_key", "Back on Pixel 9 Pro"),
            told("android", "key", "Back"),
            Step::Say(SLOW),
            called("usta: device_tap", "Wait on Pixel 9 Pro"),
            told("android", "tap", "Wait"),
        ]),
    ],
    cues: &[
        Cue {
            after: 700,
            moves: &[Move::Calls(
                Who::Main,
                &[Call::of(
                    "get_accessibility_tree",
                    r#"{"device":"ios:harbor-17-pro"}"#,
                )],
            )],
        },
        Cue {
            after: 2_600,
            moves: &[
                Move::Begins(Who::Main, &READS_THE_PIXEL),
                Move::Turns {
                    status: AgentStatus::Working,
                    activity: "Reading the screen of Pixel 9 Pro",
                },
                Move::Calls(
                    Who::Main,
                    &[Call::of(
                        "get_accessibility_tree",
                        r#"{"device":"android:harbor-pixel"}"#,
                    )],
                ),
            ],
        },
        Cue {
            after: 1_300,
            moves: &[
                Move::Ends(Who::Main),
                Move::Begins(Who::Main, &TYPES_THE_EMAIL),
                Move::Turns {
                    status: AgentStatus::Working,
                    activity: "Typing into Email on Pixel 9 Pro",
                },
                Move::Calls(
                    Who::Main,
                    &[Call::of(
                        "device_type",
                        r#"{"device":"android:harbor-pixel","ref":"e2","text":"anya@harbor.example"}"#,
                    )],
                ),
                Move::Does(Who::Main, &told("android", "type", "anya@harbor.example")),
            ],
        },
        Cue {
            after: 1_500,
            moves: &[
                Move::Ends(Who::Main),
                Move::Begins(Who::Main, &TAPS_SIGN_IN),
                Move::Turns {
                    status: AgentStatus::Working,
                    activity: "Tapping Sign in on Pixel 9 Pro",
                },
                Move::Calls(
                    Who::Main,
                    &[Call::of(
                        "device_tap",
                        r#"{"device":"android:harbor-pixel","ref":"e5"}"#,
                    )],
                ),
                Move::Does(Who::Main, &told("android", "tap", "Sign in")),
            ],
        },
        Cue {
            after: 2_000,
            moves: &[
                Move::Ends(Who::Main),
                Move::Does(Who::Main, &Step::Say(REPORT)),
                Move::Turns {
                    status: AgentStatus::ReadyForReview,
                    activity: "",
                },
            ],
        },
    ],
    ..Role::CLAUDE
};
