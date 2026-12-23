use super::beat::{Beat, Role};
use super::cast::HARBOR;
use super::{receipts_crew, receipts_long, receipts_talk};
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const ASKED: &str = "Let people add a receipt to an expense: take a photo or pick one, keep it without a network, send it later, and show it in the trip.";

const LOOKING: Beat = Beat::Play(&[
    Step::Tool {
        tool: "Grep",
        target: "class Expense",
        output: "lib/expenses/expense.dart:3:class Expense {",
        millis: 500,
        tokens: 240,
    },
    Step::Say(
        "Three parts that hardly touch the same files: storage, the form and the queue. I start them at once, and one more agent checks how they fit together.",
    ),
]);

pub(super) const ROLE: Role = Role {
    key: 0x0e0a_0001,
    project: HARBOR,
    title: "Receipts for expenses",
    prompt: ASKED,
    branch: "feature/receipts",
    slot: Some(2),
    status: AgentStatus::Working,
    gate: GateStatus::NotRun,
    activity: Some("3 subagents working"),
    context: 41_800,
    began: 190,
    turn: 146,
    beats: &[
        Beat::Prompt(ASKED),
        LOOKING,
        Beat::Acts(receipts_crew::AT_WORK),
    ],
    cues: receipts_crew::CUES,
    ..Role::CLAUDE
};

pub(super) const NAMED: Role = Role {
    turn: 104,
    began: 140,
    beats: &[
        Beat::Prompt(ASKED),
        LOOKING,
        Beat::Acts(receipts_talk::AT_WORK),
    ],
    cues: receipts_talk::CUES,
    ..ROLE
};

pub(super) const LONG: Role = Role {
    title: "Чеки для расходов",
    turn: 110,
    began: 140,
    beats: &[
        Beat::Prompt(ASKED),
        LOOKING,
        Beat::Acts(receipts_long::AT_WORK),
    ],
    cues: receipts_long::CUES,
    ..ROLE
};
