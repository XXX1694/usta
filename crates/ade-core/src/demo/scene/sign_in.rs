use super::beat::{Beat, Cue, Ending, Helper, Move, Role, Who};
use super::cast::HARBOR;
use crate::demo::harbor::BIOMETRIC_UNLOCK as JOB;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus, PermissionMode};

pub(super) const KEY: u32 = 2;
const QUESTION: &str = "What should happen on a phone with no Face ID or fingerprint set up?";
const LOOKED: &[Step] = JOB.steps.split_at(5).0;
const BUILT: &[Step] = JOB.steps.split_at(39).0;
const IOS: &str = "ios";

const BASE: Role = Role {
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
        Step::Device {
            platform: IOS,
            action: "device_start",
            detail: "ios:harbor-phone",
        },
        Step::Device {
            platform: IOS,
            action: "open_app",
            detail: "app.harbor.expenses",
        },
        Step::Device {
            platform: IOS,
            action: "verify_begin",
            detail: "Sign in with Face ID",
        },
        Step::Device {
            platform: IOS,
            action: "read_screen",
            detail: "11 elements",
        },
        Step::Device {
            platform: IOS,
            action: "check_passed",
            detail: "Password path: email, password and Sign in are in place",
        },
        Step::Device {
            platform: IOS,
            action: "check_passed",
            detail: "Face ID button is shown under Sign in",
        },
    ],
    ending: Ending::Doing(&TAPS_FACE_ID),
}];

const TAPS_FACE_ID: Step = Step::Device {
    platform: IOS,
    action: "tap",
    detail: "Use Face ID",
};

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
            moves: &[Move::Ends(Who::Helper(0)), Move::Touches],
        },
        Cue {
            after: 1_300,
            moves: &[Move::Does(
                Who::Helper(0),
                &Step::Device {
                    platform: IOS,
                    action: "check_passed",
                    detail: "The Face ID sheet opens over sign-in",
                },
            )],
        },
        Cue {
            after: 1_200,
            moves: &[
                Move::Does(
                    Who::Helper(0),
                    &Step::Device {
                        platform: IOS,
                        action: "read_screen",
                        detail: "17 elements",
                    },
                ),
                Move::Touches,
            ],
        },
        Cue {
            after: 1_100,
            moves: &[Move::Does(
                Who::Helper(0),
                &Step::Device {
                    platform: IOS,
                    action: "check_passed",
                    detail: "Trips are shown after Face ID, no password asked",
                },
            )],
        },
        Cue {
            after: 1_000,
            moves: &[
                Move::Does(
                    Who::Helper(0),
                    &Step::Device {
                        platform: IOS,
                        action: "verify_finish",
                        detail: "4 passed, 0 failed",
                    },
                ),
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
