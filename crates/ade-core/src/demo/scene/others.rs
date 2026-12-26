use super::beat::{Beat, Cue, Move, Role, Who};
use super::cast::{ATLAS, HARBOR, LEDGER, PULSE, TIDE_CLI};
use crate::demo::atlas::PAYMENTS_EMPTY_STATE as EMPTY_STATE;
use crate::demo::harbor_fixes::CURRENCY_PICKER;
use crate::demo::ledger::{IDEMPOTENCY_KEYS, RATE_LIMIT_HEADERS};
use crate::demo::script::Step;
use crate::session::{AgentKind, AgentStatus, DiffStat, GateStatus};

const MINUTE: u32 = 60;
const HOUR: u32 = 60 * MINUTE;
const DAY: u32 = 24 * HOUR;

pub(super) const JUST_STARTED: Role = Role {
    key: 9,
    project: HARBOR,
    title: "New session",
    branch: "main",
    status: AgentStatus::Idle,
    context: 0,
    began: 38,
    heard: 6,
    ..Role::CLAUDE
};

pub(super) const GIVEN_AT_ONCE: Role = Role {
    key: 14,
    project: HARBOR,
    title: "Split a bill unevenly",
    prompt: "Split a bill unevenly: by shares, by percents and by exact amounts",
    branch: "task/dec-26-3f9a",
    slot: Some(3),
    status: AgentStatus::Idle,
    context: 0,
    began: 3,
    heard: 3,
    cues: &[
        Cue {
            after: 0,
            moves: &[],
        },
        Cue {
            after: 1_400,
            moves: &[Move::Does(
                Who::Main,
                &Step::Say("I'll look at how a bill is split today, then add the three ways."),
            )],
        },
    ],
    ..Role::CLAUDE
};

pub(super) const PAYMENTS: Role = Role {
    key: 4,
    project: ATLAS,
    title: EMPTY_STATE.title,
    prompt: EMPTY_STATE.prompt,
    branch: EMPTY_STATE.branch,
    slot: Some(2),
    model: "Sonnet 5.5",
    orchestrates: false,
    activity: Some("Writing PaymentsList.test.tsx"),
    tasks: EMPTY_STATE.tasks,
    context: 17_200,
    began: 5 * MINUTE + 20,
    heard: 9,
    turn: 48,
    beats: &[
        Beat::Prompt(EMPTY_STATE.prompt),
        Beat::Play(&[Step::Say(EMPTY_STATE.opening)]),
        Beat::Play(EMPTY_STATE.steps.split_at(7).0),
    ],
    cues: &[
        Cue {
            after: 900,
            moves: &[
                Move::Does(Who::Main, &EMPTY_STATE.steps[8]),
                Move::Does(Who::Main, &Step::TaskDone(1)),
                Move::Turns {
                    status: AgentStatus::Working,
                    activity: "Running npm test",
                },
            ],
        },
        Cue {
            after: 1_800,
            moves: &[
                Move::Does(Who::Main, &EMPTY_STATE.steps[11]),
                Move::Does(Who::Main, &Step::Say(EMPTY_STATE.closing)),
                Move::Turns {
                    status: AgentStatus::ReadyForReview,
                    activity: "Ready for review",
                },
            ],
        },
    ],
    ..Role::CLAUDE
};

const CODEX: Role = Role {
    project: LEDGER,
    agent: AgentKind::Codex,
    model: "codex",
    effort: None,
    orchestrates: false,
    plan: None,
    ..Role::CLAUDE
};

pub(super) const TRANSFERS: Role = Role {
    key: 5,
    title: IDEMPOTENCY_KEYS.title,
    prompt: IDEMPOTENCY_KEYS.prompt,
    branch: IDEMPOTENCY_KEYS.branch,
    activity: Some("Replaying the stored response"),
    tasks: IDEMPOTENCY_KEYS.tasks,
    context: 31_500,
    began: 14 * MINUTE + 30,
    heard: 21,
    turn: 172,
    beats: &[
        Beat::Prompt(IDEMPOTENCY_KEYS.prompt),
        Beat::Play(&[Step::Say(IDEMPOTENCY_KEYS.opening)]),
        Beat::Play(IDEMPOTENCY_KEYS.steps.split_at(11).0),
        Beat::Play(&[Step::TaskStart(2)]),
    ],
    ..CODEX
};

pub(super) const RATE_LIMITS: Role = Role {
    key: 6,
    title: RATE_LIMIT_HEADERS.title,
    prompt: RATE_LIMIT_HEADERS.prompt,
    branch: RATE_LIMIT_HEADERS.branch,
    slot: Some(1),
    status: AgentStatus::ReadyForReview,
    gate: GateStatus::Passed,
    activity: Some("Ready for review"),
    tasks: RATE_LIMIT_HEADERS.tasks,
    context: 28_700,
    began: 32 * MINUTE,
    heard: 11 * MINUTE + 25,
    beats: &[
        Beat::Prompt(RATE_LIMIT_HEADERS.prompt),
        Beat::Play(&[Step::Say(RATE_LIMIT_HEADERS.opening)]),
        Beat::Play(RATE_LIMIT_HEADERS.steps),
        Beat::Play(&[Step::Say(RATE_LIMIT_HEADERS.closing)]),
    ],
    ..CODEX
};

const ENDED: Role = Role {
    status: AgentStatus::Done,
    gate: GateStatus::Passed,
    activity: Some("Done"),
    plan: None,
    ..Role::CLAUDE
};

pub(super) const CURRENCY: Role = Role {
    key: 8,
    project: HARBOR,
    title: CURRENCY_PICKER.title,
    prompt: CURRENCY_PICKER.prompt,
    branch: CURRENCY_PICKER.branch,
    context: 44_900,
    began: 4 * HOUR,
    heard: 3 * HOUR + 10 * MINUTE,
    beats: &[
        Beat::Prompt(CURRENCY_PICKER.prompt),
        Beat::Play(&[Step::Say(CURRENCY_PICKER.opening)]),
        Beat::Play(CURRENCY_PICKER.steps),
        Beat::Play(&[Step::Say(CURRENCY_PICKER.closing)]),
    ],
    ..ENDED
};

pub(super) const WIDGET: Role = Role {
    key: 10,
    project: PULSE,
    title: "Widget timeline refreshes after a workout sync",
    prompt: "The Home Screen widget shows stale rings until the app is opened.",
    branch: "fix/widget-timeline-refresh",
    slot: Some(1),
    diff: DiffStat {
        added: 46,
        removed: 9,
        files: 3,
    },
    began: 2 * HOUR,
    heard: 95 * MINUTE,
    beats: &[
        Beat::Prompt(
            "The Home Screen widget shows stale rings until the app is opened. Reload its timeline when a workout sync finishes.",
        ),
        Beat::Play(&[Step::Say(
            "The widget now reloads its timeline when a sync ends. I also dropped the hourly refresh: it is no longer needed and it cost battery.",
        )]),
    ],
    ..ENDED
};

pub(super) const RINGS: Role = Role {
    key: 11,
    project: PULSE,
    title: "Weekly summary counts swims in metres",
    prompt: "Swims are added up as kilometres in the weekly summary.",
    branch: "fix/swim-distance",
    diff: DiffStat {
        added: 18,
        removed: 6,
        files: 2,
    },
    began: 2 * DAY + 5 * HOUR,
    heard: 2 * DAY + 4 * HOUR,
    beats: &[
        Beat::Prompt(
            "Swims are added up as kilometres in the weekly summary. They should be metres.",
        ),
        Beat::Play(&[Step::Say(
            "Swims are shown in metres everywhere, and one test covers a week with a swim and a run.",
        )]),
    ],
    ..ENDED
};

pub(super) const COMPLETIONS: Role = Role {
    key: 12,
    project: TIDE_CLI,
    title: "Shell completions for zsh and fish",
    prompt: "Generate completions for zsh and fish at build time.",
    branch: "feature/completions",
    diff: DiffStat {
        added: 112,
        removed: 4,
        files: 5,
    },
    began: DAY + 3 * HOUR,
    heard: DAY + 2 * HOUR,
    beats: &[
        Beat::Prompt(
            "Generate completions for zsh and fish at build time and ship them in the archive.",
        ),
        Beat::Play(&[Step::Say(
            "`build.rs` writes both files and the release archive carries them under `completions/`.",
        )]),
    ],
    ..ENDED
};
