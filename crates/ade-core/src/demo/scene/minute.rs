use std::time::Duration;

use chrono::{DateTime, Utc};

use super::beat::{Beat, Call, Cue, Move, Night, Role, Telling, Who, session_id};
use super::cast::{self, HARBOR};
use super::minute_steps::*;
use super::others::{CURRENCY, PAYMENTS, TRANSFERS, WIDGET};
use super::player::Player;
use super::receipts_steps::read;
use super::teller::Teller;
use super::{Shows, Staged};
use crate::demo::script::Step;
use crate::session::AgentStatus;

pub const MINUTE_TASK: &str = "Add Face ID to the sign-in screen";

const QUESTION: &str = "What should happen on a phone with no Face ID?";
const MAIN: Who = Who::Main;
const PORTS: Who = Who::Helper(0);
const SCREENS: Who = Who::Helper(1);
const QA: Who = Who::Helper(2);

const TRIPS: Role = Role {
    key: 61,
    project: HARBOR,
    title: "Trip totals in the currency of the trip",
    prompt: "Show the total of a trip in the currency of the trip.",
    branch: "feature/trip-totals",
    slot: Some(1),
    tasks: &[
        "Convert the amounts",
        "Show the total",
        "Cover it with tests",
    ],
    status: AgentStatus::Working,
    activity: Some("Reading trip_summary.dart"),
    context: 22_400,
    began: 260,
    heard: 6,
    turn: 96,
    beats: &[
        Beat::Prompt("Show the total of a trip in the currency of the trip."),
        Beat::Play(&[
            Step::Say("I'll look at how a total is made today."),
            read("lib/trips/trip.dart"),
            Step::TaskStart(0),
            read("lib/trips/trip_summary.dart"),
        ]),
    ],
    ..Role::CLAUDE
};

const COMPANY: [&Role; 5] = [&TRIPS, &PAYMENTS, &TRANSFERS, &CURRENCY, &WIDGET];

const STAR: Role = Role {
    key: 60,
    project: HARBOR,
    title: "Face ID on the sign-in screen",
    prompt: MINUTE_TASK,
    branch: "feature/face-id",
    slot: Some(2),
    tasks: &[
        "Put Face ID behind a port",
        "Add the button",
        "Check it on a phone",
        "Cover it with tests",
    ],
    status: AgentStatus::Working,
    activity: Some("Reading the sign-in screen"),
    context: 11_800,
    heard: 0,
    cues: CUES,
    ..Role::CLAUDE
};

const CUES: &[Cue] = &[
    Cue {
        after: 700,
        moves: &[
            Move::Tells(Telling::Works),
            Move::Does(
                MAIN,
                &Step::Say(
                    "I'll read the sign-in screen first. The password stays as it is, Face ID comes beside it.",
                ),
            ),
        ],
    },
    Cue {
        after: 900,
        moves: &[Move::Does(MAIN, &LOOKS)],
    },
    Cue {
        after: 900,
        moves: &[Move::Does(MAIN, &READS_THE_BLOC)],
    },
    Cue {
        after: 1_500,
        moves: &[
            Move::Does(
                MAIN,
                &Step::Say("It is four steps. Two helpers take the first two side by side."),
            ),
            Move::Does(MAIN, &Step::TaskStart(0)),
            Move::Does(MAIN, &Step::TaskStart(1)),
            Move::Hires(MAIN, &HIRED[0]),
            Move::Hires(MAIN, &HIRED[1]),
            Move::Turns {
                status: AgentStatus::Working,
                activity: "2 agents at work",
            },
        ],
    },
    Cue {
        after: 1_300,
        moves: &[
            Move::Tells(Telling::Oversees),
            Move::Shows(Shows::Home),
            Move::Does(PORTS, &ADDS_THE_PACKAGE),
            Move::Does(SCREENS, &READS_THE_SCREEN),
        ],
    },
    Cue {
        after: 1_700,
        moves: &[Move::Does(PORTS, &PORT)],
    },
    Cue {
        after: 1_500,
        moves: &[Move::Does(SCREENS, &BUTTON)],
    },
    Cue {
        after: 1_500,
        moves: &[
            Move::HandsIn(0, "Face ID has a port of its own.", 9_300),
            Move::Does(MAIN, &Step::TaskDone(0)),
        ],
    },
    Cue {
        after: 900,
        moves: &[
            Move::HandsIn(1, "The button stands under Sign in.", 8_100),
            Move::Does(MAIN, &Step::TaskDone(1)),
            Move::Does(
                MAIN,
                &Step::Say("Both are in. Now I look at it on the phone."),
            ),
            Move::Does(MAIN, &Step::TaskStart(2)),
            Move::Hires(MAIN, &HIRED[2]),
            Move::Turns {
                status: AgentStatus::Working,
                activity: "Walking through sign-in on the phone",
            },
        ],
    },
    Cue {
        after: 1_500,
        moves: &[
            Move::Tells(Telling::Checks),
            Move::Shows(Shows::Phone),
            Move::Begins(QA, &TYPES_THE_EMAIL),
        ],
    },
    Cue {
        after: 1_100,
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
        after: 1_500,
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
        after: 1_500,
        moves: &[
            Move::Ends(QA),
            Move::Begins(QA, &TAPS_FACE_ID),
            Move::Calls(QA, &[Call::of("device_tap", r#"{"ref":"e6"}"#)]),
        ],
    },
    Cue {
        after: 1_500,
        moves: &[
            Move::Ends(QA),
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
        after: 1_700,
        moves: &[
            Move::Ends(QA),
            Move::Does(QA, &SEES_THE_TRIPS),
            Move::Does(QA, &BOTH_WAYS_WORK),
            Move::HandsIn(2, "Both ways in work on the phone.", 6_700),
            Move::Does(MAIN, &Step::TaskDone(2)),
        ],
    },
    Cue {
        after: 2_000,
        moves: &[
            Move::Tells(Telling::Sleeps),
            Move::Queues(Night::Falls),
            Move::Shows(Shows::Home),
        ],
    },
    Cue {
        after: 4_000,
        moves: &[
            Move::Tells(Telling::Wakes),
            Move::Queues(Night::IsOver),
            Move::Shows(Shows::Home),
        ],
    },
    Cue {
        after: 5_500,
        moves: &[
            Move::Tells(Telling::Calls),
            Move::Puts {
                question: QUESTION,
                options: &[
                    "Hide the button",
                    "Show it and explain how to turn Face ID on",
                    "Ask for the passcode instead",
                ],
                about: &[
                    "Nobody sees what does not work",
                    "One tap leads to the settings of the phone",
                    "Works on every phone, less private",
                ],
            },
            Move::Shows(Shows::Home),
            Move::Rests,
        ],
    },
    Cue {
        after: 1_600,
        moves: &[
            Move::Shows(Shows::Chat),
            Move::Does(
                MAIN,
                &Step::Say("Clear, I do it that way and cover it with tests."),
            ),
            Move::Does(MAIN, &Step::TaskStart(3)),
        ],
    },
    Cue {
        after: 1_200,
        moves: &[
            Move::Does(MAIN, &UNLOCK),
            Move::Turns {
                status: AgentStatus::Working,
                activity: "Writing auth_bloc.dart",
            },
        ],
    },
    Cue {
        after: 1_300,
        moves: &[Move::Does(MAIN, &TESTS)],
    },
    Cue {
        after: 900,
        moves: &[
            Move::Begins(MAIN, &ALL_TESTS),
            Move::Turns {
                status: AgentStatus::Working,
                activity: "Running flutter test",
            },
        ],
    },
    Cue {
        after: 1_900,
        moves: &[
            Move::Ends(MAIN),
            Move::Does(MAIN, &Step::TaskDone(3)),
            Move::Hires(MAIN, &HIRED[3]),
        ],
    },
    Cue {
        after: 1_600,
        moves: &[Move::HandsIn(
            3,
            "Approved. The password still works and no test needs a phone.",
            5_200,
        )],
    },
    Cue {
        after: 1_200,
        moves: &[
            Move::Does(
                MAIN,
                &Step::Say(
                    "Face ID is in, beside the password. All 14 tests pass, and both ways were tried on the phone.",
                ),
            ),
            Move::Turns {
                status: AgentStatus::ReadyForReview,
                activity: "Ready for review",
            },
            Move::Tells(Telling::Ready),
            Move::Shows(Shows::Changes),
            Move::Rests,
        ],
    },
    Cue {
        after: 300,
        moves: &[
            Move::Tells(Telling::Over),
            Move::Turns {
                status: AgentStatus::Done,
                activity: "Done",
            },
        ],
    },
];

pub fn minute(now: DateTime<Utc>) -> Staged {
    let mut events = cast::projects(now);
    let mut turns = Vec::new();
    let mut tellers = Vec::new();
    for role in COMPANY {
        let mut teller = Teller::telling(role, now);
        events.extend(teller.take_events());
        if role.turn > 0 {
            let turn = Duration::from_secs(u64::from(role.turn));
            turns.push((teller.session_id(), turn));
        }
        tellers.push(teller);
    }
    let lead = session_id(STAR.key);
    Staged {
        events,
        shown: None,
        phone: None,
        turns,
        left_at: None,
        player: Player::new(tellers, lead, STAR.cues).waiting_for(&STAR),
        task: None,
        returns: super::Returns::default(),
    }
}
