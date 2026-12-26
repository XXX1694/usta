use super::beat::{Beat, Cue, Move, Role, Who};
use super::rested::SENT;
use crate::demo::script::Step;
use crate::session::{AgentStatus, DiffStat, GateStatus};

const MINUTE: u32 = 60;

const FEWER: Step = Step::Edit {
    path: "lib/expenses/currency_picker.dart",
    added: 2,
    removed: 1,
    diff: "@@ -24,1 +24,2 @@ class _CurrencyPickerState extends State<CurrencyPicker> {\n-  late String code = currencies.first;\n+  late final List<String> shown = usedBefore(widget.tripId);\n+  late String code = shown.first;",
};

const GREEN: Step = Step::Gate {
    check: "tests",
    command: "flutter test test/expenses",
    passed: true,
    verdict: "tests passed (15)",
    output: "00:03 +15: All tests passed!",
    millis: 2_600,
};

pub(super) const ASKS: Role = Role {
    title: "A shorter list of currencies",
    prompt: "The list of currencies is too long. Can it be shorter?",
    branch: "feature/currency-list",
    gate: GateStatus::NotRun,
    diff: DiffStat {
        added: 0,
        removed: 0,
        files: 0,
    },
    heard: 2 * MINUTE,
    began: 5 * MINUTE,
    beats: &[
        Beat::Prompt("The list of currencies is too long. Can it be shorter?"),
        Beat::Play(&[Step::Say(
            "The list holds 162 currencies, and people used 9 of them last month. Two ways to make it shorter:\n\n1. Show the ones of earlier trips first and the rest behind a search. Nothing is hidden.\n2. Keep only the currencies of the countries in the trip. The list is shorter, but a stopover can miss.\n\nWhich one do you want?",
        )]),
    ],
    cues: &[Cue {
        after: 2_400,
        moves: &[
            Move::Does(Who::Main, &FEWER),
            Move::Does(Who::Main, &GREEN),
            Move::Does(
                Who::Main,
                &Step::Say(
                    "The picker shows the currencies of earlier trips first, the rest stand behind the search.",
                ),
            ),
            Move::Turns {
                status: AgentStatus::ReadyForReview,
                activity: "Ready for review",
            },
        ],
    }],
    ..SENT
};

pub(super) const IN_A_COPY: Role = Role {
    slot: Some(2),
    ..SENT
};
