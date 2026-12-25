use super::beat::{Beat, Call, Cue, Ending, Helper, Move, Role, Who, on_the_phone};
use super::cast::HARBOR;
use crate::demo::harbor::BIOMETRIC_UNLOCK as JOB;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus, PermissionMode};

pub(super) const KEY: u32 = 2;
const QUESTION: &str = "What should happen on a phone with no Face ID or fingerprint set up?";
const LOOKED: &[Step] = JOB.steps.split_at(5).0;
pub(super) const BUILT: &[Step] = JOB.steps.split_at(39).0;

pub(super) const BASE: Role = Role {
    key: KEY,
    project: HARBOR,
    title: JOB.title,
    prompt: JOB.prompt,
    branch: JOB.branch,
    slot: Some(2),
    tasks: JOB.tasks,
    ..Role::CLAUDE
};

pub(super) const ASKING: Role = Role {
    mode: PermissionMode::AcceptEdits,
    status: AgentStatus::NeedsYou,
    activity: Some("Waiting for an answer"),
    attention: Some(QUESTION),
    context: 19_300,
    began: 510,
    heard: 215,
    beats: &[
        Beat::Prompt(JOB.prompt),
        Beat::Play(&[Step::Say(JOB.opening)]),
        Beat::Play(LOOKED),
        Beat::Play(&[Step::Say(
            "The sign-in flow is small: one bloc, one screen, one repository. `local_auth` tells three cases apart, and one of them needs your decision:\n\n- Face ID or a fingerprint is ready to use\n- the phone has a sensor, but nothing is set up\n- there is no sensor at all, so the button is never shown",
        )]),
        Beat::Question {
            question: QUESTION,
            options: &[
                "Hide the button until something is set up",
                "Show the button and explain how to set it up",
                "Ask for the passcode of the phone instead",
            ],
            about: &[
                "Nobody sees what does not work yet",
                "One tap leads to the settings of the phone",
                "Works on every phone, less private",
            ],
        },
    ],
    cues: &[
        Cue {
            after: 800,
            moves: &[
                Move::Does(
                    Who::Main,
                    &Step::Say(
                        "Clear. I'll start with the port over `local_auth`, so the bloc can be tested without a phone.",
                    ),
                ),
                Move::Does(Who::Main, &Step::TaskStart(0)),
            ],
        },
        Cue {
            after: 1_200,
            moves: &[Move::Does(Who::Main, &JOB.steps[8])],
        },
        Cue {
            after: 900,
            moves: &[Move::Does(Who::Main, &JOB.steps[9])],
        },
    ],
    ..BASE
};

const CHECKER: &[Helper] = &[Helper {
    role: "QA",
    task: "Walk through sign-in on the phone",
    seconds: 74,
    steps: &[
        on_the_phone("device_start", "ios:harbor-phone"),
        on_the_phone("open_app", "app.harbor.expenses"),
        on_the_phone("verify_begin", "Sign in with Face ID"),
        on_the_phone("read_screen", "7 elements"),
        on_the_phone("check_passed", "Face ID button is shown under Sign in"),
    ],
    ending: Ending::Doing(&TYPES_THE_EMAIL),
}];

const TYPES_THE_EMAIL: Step = on_the_phone("type", "anya@harbor.example");
const TYPES_THE_PASSWORD: Step = on_the_phone("type", "password ••••");
const TAPS_FACE_ID: Step = on_the_phone("tap", "Use Face ID");
const LOOKS_AT_THE_PHONE: Step = on_the_phone("tap", "Face ID");
const SCROLLS: Step = on_the_phone("swipe", "up the list of trips");
const QA: Who = Who::Helper(0);

pub(super) const CHECKING: Role = Role {
    status: AgentStatus::Working,
    gate: GateStatus::Passed,
    activity: Some("Walking through sign-in on the phone"),
    context: 71_600,
    began: 1_980,
    turn: 97,
    beats: &[
        Beat::Prompt(JOB.prompt),
        Beat::Play(&[Step::Say(JOB.opening)]),
        Beat::Play(BUILT),
        Beat::Prompt("Now check it on the phone, the password path too."),
        Beat::Play(&[Step::Say(
            "The harbor_app build is on the phone. A subagent walks through both paths there, you can follow it in **Preview**.",
        )]),
        Beat::Crew(CHECKER),
    ],
    cues: &[
        Cue {
            after: 900,
            moves: &[Move::Calls(
                QA,
                &[
                    Call::of("verify_begin", r#"{"name":"Sign in with Face ID"}"#),
                    Call::of("get_accessibility_tree", "{}"),
                    Call::of(
                        "device_type",
                        r#"{"ref":"e2","text":"anya@harbor.example"}"#,
                    ),
                ],
            )],
        },
        Cue {
            after: 1_100,
            moves: &[
                Move::Ends(QA),
                Move::Begins(QA, &TYPES_THE_PASSWORD),
                Move::Calls(
                    QA,
                    &[Call::of(
                        "device_type",
                        r#"{"ref":"e3","text":"lighthouse-26"}"#,
                    )],
                ),
            ],
        },
        Cue {
            after: 1_000,
            moves: &[
                Move::Ends(QA),
                Move::Does(
                    QA,
                    &on_the_phone("check_passed", "Email and password are filled in"),
                ),
                Move::Calls(
                    QA,
                    &[Call::of(
                        "verify_check",
                        r#"{"name":"Both fields filled in","passed":true}"#,
                    )],
                ),
            ],
        },
        Cue {
            after: 1_000,
            moves: &[
                Move::Begins(QA, &TAPS_FACE_ID),
                Move::Calls(QA, &[Call::of("device_tap", r#"{"ref":"e6"}"#)]),
            ],
        },
        Cue {
            after: 1_000,
            moves: &[
                Move::Ends(QA),
                Move::Does(
                    QA,
                    &on_the_phone("check_passed", "The Face ID sheet opens over sign-in"),
                ),
                Move::Begins(QA, &LOOKS_AT_THE_PHONE),
                Move::Calls(
                    QA,
                    &[
                        Call::of("get_accessibility_tree", "{}"),
                        Call::of("device_tap", r#"{"ref":"e1"}"#),
                    ],
                ),
            ],
        },
        Cue {
            after: 1_100,
            moves: &[
                Move::Ends(QA),
                Move::Begins(QA, &SCROLLS),
                Move::Calls(
                    QA,
                    &[
                        Call::of("get_accessibility_tree", "{}"),
                        Call::of(
                            "device_swipe",
                            r#"{"from_x":201,"from_y":640,"to_x":201,"to_y":330}"#,
                        ),
                    ],
                ),
            ],
        },
        Cue {
            after: 1_100,
            moves: &[
                Move::Ends(QA),
                Move::Does(
                    QA,
                    &on_the_phone(
                        "check_passed",
                        "Trips are shown after Face ID, no password asked",
                    ),
                ),
                Move::Calls(
                    QA,
                    &[Call::of(
                        "verify_check",
                        r#"{"name":"Trips after Face ID","passed":true}"#,
                    )],
                ),
            ],
        },
        Cue {
            after: 1_000,
            moves: &[
                Move::Does(QA, &on_the_phone("verify_finish", "4 passed, 0 failed")),
                Move::Reports(
                    0,
                    "Both paths work on the phone. Four checks passed and none failed.",
                ),
            ],
        },
        Cue {
            after: 1_200,
            moves: &[
                Move::Does(Who::Main, &Step::Say(JOB.closing)),
                Move::Turns {
                    status: AgentStatus::ReadyForReview,
                    activity: "Ready for review",
                },
            ],
        },
    ],
    ..BASE
};
