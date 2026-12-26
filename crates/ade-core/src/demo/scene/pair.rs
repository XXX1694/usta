use super::beat::{Beat, Call, Cue, Ending, Helper, Move, Role, Who, called, on_the_phone};
use super::sign_in::{BASE, BUILT};
use crate::demo::harbor::BIOMETRIC_UNLOCK as JOB;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const QA: Who = Who::Helper(0);
const DESIGN: Who = Who::Helper(1);
const LOOKS: Call = Call::of("get_accessibility_tree", "{}");
const TYPES_THE_EMAIL: Step = on_the_phone("type", "anya@harbor.example");
const TYPES_THE_PASSWORD: Step = on_the_phone("type", "password ••••");
const TAPS_SIGN_IN: Step = on_the_phone("tap", "Sign in");
const SCROLLS: Step = on_the_phone("swipe", "up the list of trips");
const ADDS_AN_EXPENSE: Step = on_the_phone("tap", "New expense");
const SEARCHES: Step = on_the_phone("type", "euro");
const CLOSES: Step = on_the_phone("tap", "Close");

const CREW: &[Helper] = &[
    Helper {
        role: "QA",
        task: "Walk through sign-in and a new expense",
        seconds: 41,
        steps: &[
            called("usta: device_start", "Harbor phone"),
            on_the_phone("device_start", "ios:harbor-phone"),
            on_the_phone("open_app", "app.harbor.expenses"),
            called("usta: get_accessibility_tree", "the screen of Harbor phone"),
            on_the_phone("read_screen", "7 elements"),
        ],
        ending: Ending::Doing(&TYPES_THE_EMAIL),
    },
    Helper {
        role: "Design",
        task: "Compare the screens with the design",
        seconds: 38,
        steps: &[
            called("usta: get_accessibility_tree", "the screen of Harbor phone"),
            on_the_phone("read_screen", "7 elements"),
        ],
        ending: Ending::Doing(&TYPES_THE_PASSWORD),
    },
];

pub(super) const ROLE: Role = Role {
    status: AgentStatus::Working,
    gate: GateStatus::Passed,
    activity: Some("Two subagents share the phone"),
    context: 74_200,
    began: 1_980,
    turn: 58,
    beats: &[
        Beat::Prompt(JOB.prompt),
        Beat::Play(&[Step::Say(JOB.opening)]),
        Beat::Play(BUILT),
        Beat::Prompt("Check it on the phone and compare it with the design."),
        Beat::Play(&[Step::Say(
            "Two subagents share the phone: one walks through the app, the other compares the screens with the design.",
        )]),
        Beat::Crew(CREW),
    ],
    cues: &[
        Cue {
            after: 900,
            moves: &[
                Move::Calls(
                    QA,
                    &[
                        Call::of("verify_begin", r#"{"name":"Sign in and add an expense"}"#),
                        LOOKS,
                        Call::of(
                            "device_type",
                            r#"{"ref":"e2","text":"anya@harbor.example"}"#,
                        ),
                    ],
                ),
                Move::Calls(
                    DESIGN,
                    &[
                        LOOKS,
                        Call::of("device_type", r#"{"ref":"e3","text":"lighthouse-26"}"#),
                    ],
                ),
            ],
        },
        Cue {
            after: 1_200,
            moves: &[
                Move::Ends(QA),
                Move::Ends(DESIGN),
                Move::Begins(QA, &TAPS_SIGN_IN),
                Move::Calls(QA, &[Call::of("device_tap", r#"{"ref":"e5"}"#)]),
            ],
        },
        Cue {
            after: 1_100,
            moves: &[
                Move::Ends(QA),
                Move::Begins(DESIGN, &SCROLLS),
                Move::Calls(
                    DESIGN,
                    &[
                        LOOKS,
                        Call::of(
                            "device_swipe",
                            r#"{"from_x":300,"from_y":640,"to_x":300,"to_y":330}"#,
                        ),
                    ],
                ),
            ],
        },
        Cue {
            after: 1_200,
            moves: &[
                Move::Ends(DESIGN),
                Move::Begins(QA, &ADDS_AN_EXPENSE),
                Move::Calls(QA, &[LOOKS, Call::of("device_tap", r#"{"ref":"e6"}"#)]),
            ],
        },
        Cue {
            after: 1_100,
            moves: &[
                Move::Ends(QA),
                Move::Begins(DESIGN, &SEARCHES),
                Move::Calls(
                    DESIGN,
                    &[
                        LOOKS,
                        Call::of("device_tap", r#"{"ref":"e3"}"#),
                        Call::of("device_type", r#"{"ref":"e3","text":"euro"}"#),
                        Call::of("device_tap", r#"{"ref":"e1"}"#),
                        Call::of("device_key", r#"{"key":"backspace"}"#),
                        Call::of("device_tap", r#"{"ref":"e3"}"#),
                    ],
                ),
            ],
        },
        Cue {
            after: 1_600,
            moves: &[
                Move::Ends(DESIGN),
                Move::Does(QA, &on_the_phone("read_screen", "6 elements")),
                Move::Calls(QA, &[Call::of("device_tap", r#"{"ref":"e19"}"#)]),
            ],
        },
        Cue {
            after: 1_400,
            moves: &[
                Move::Begins(DESIGN, &CLOSES),
                Move::Calls(DESIGN, &[Call::of("device_tap", r#"{"ref":"e2"}"#)]),
            ],
        },
        Cue {
            after: 1_200,
            moves: &[
                Move::Ends(DESIGN),
                Move::Does(QA, &on_the_phone("check_passed", "Trips are shown again")),
                Move::Does(
                    DESIGN,
                    &on_the_phone(
                        "check_failed",
                        "The close button is 30 points, the design has 44",
                    ),
                ),
                Move::Calls(
                    QA,
                    &[Call::of(
                        "verify_check",
                        r#"{"name":"Trips are shown again","passed":true}"#,
                    )],
                ),
                Move::Calls(
                    DESIGN,
                    &[Call::of(
                        "verify_check",
                        r#"{"name":"Close button too small","passed":false,"detail":"30 points, the design has 44"}"#,
                    )],
                ),
            ],
        },
        Cue {
            after: 1_400,
            moves: &[
                Move::Reports(0, "Sign-in and a new expense work on the phone."),
                Move::Reports(
                    1,
                    "One difference: the close button of the currency sheet is 30 points, the design has 44.",
                ),
                Move::Does(
                    Who::Main,
                    &Step::Say(
                        "The app works. One difference from the design is left: the close button is too small.",
                    ),
                ),
                Move::Turns {
                    status: AgentStatus::ReadyForReview,
                    activity: "Ready for review",
                },
            ],
        },
    ],
    ..BASE
};
