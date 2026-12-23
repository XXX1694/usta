use super::beat::{Cue, Ending, Helper, Move, Who};
use crate::demo::script::Step;
use crate::session::AgentStatus;

pub(super) const FINISHED: &[Helper] = &[
    Helper {
        role: "Implementer",
        task: "Keep a weight for every person",
        seconds: 161,
        steps: &[
            Step::Tool {
                tool: "Read",
                target: "lib/expenses/expense.dart",
                output: "class Expense {\n  const Expense({\n    required this.id,\n    required this.amount,",
                millis: 600,
                tokens: 1_480,
            },
            Step::Tool {
                tool: "Read",
                target: "lib/money/money.dart",
                output: "extension type const Money(int cents) {\n  static const zero = Money(0);\n\n  Money part(int weight, int whole) => Money(cents * weight ~/ whole);",
                millis: 500,
                tokens: 900,
            },
            Step::Edit {
                path: "lib/split/split.dart",
                added: 26,
                removed: 0,
                diff: include_str!("text/split.diff"),
            },
            Step::Edit {
                path: "lib/expenses/expense.dart",
                added: 11,
                removed: 3,
                diff: include_str!("text/expense.diff"),
            },
            Step::Shell {
                command: "flutter test test/expenses test/split",
                output: "00:05 +15: All tests passed!",
                exit_code: 0,
                millis: 5_300,
            },
        ],
        ending: Ending::Reported(include_str!("text/splits_weights_report.md")),
    },
    Helper {
        role: "Implementer",
        task: "Settle up with one rounding",
        seconds: 188,
        steps: &[
            Step::Tool {
                tool: "Read",
                target: "lib/settle/settle_up.dart",
                output: "class SettleUp {\n  Map<PersonId, Money> balances(Iterable<Expense> expenses) {",
                millis: 600,
                tokens: 2_260,
            },
            Step::Tool {
                tool: "Grep",
                target: ".rounded",
                output: "lib/settle/settle_up.dart:23:      final share = expense.share.rounded;",
                millis: 400,
                tokens: 210,
            },
            Step::Edit {
                path: "lib/settle/settle_up.dart",
                added: 5,
                removed: 3,
                diff: include_str!("text/settle_up.diff"),
            },
            Step::Shell {
                command: "flutter test test/settle",
                output: "00:04 +11 -1: Some tests failed.",
                exit_code: 1,
                millis: 4_800,
            },
        ],
        ending: Ending::Reported(include_str!("text/splits_settle_report.md")),
    },
];

const PERCENT_TESTS: Step = Step::Shell {
    command: "flutter test test/split/percent_test.dart",
    output: "00:03 +5: All tests passed!",
    exit_code: 0,
    millis: 3_700,
};

pub(super) const RUNNING: &[Helper] = &[
    Helper {
        role: "Implementer",
        task: "Show who owes what in the trip summary",
        seconds: 112,
        steps: &[
            Step::Tool {
                tool: "Read",
                target: "lib/trips/trip_summary.dart",
                output: "class TripSummary extends StatelessWidget {\n  const TripSummary({required this.trip, required this.onSettled, super.key});",
                millis: 600,
                tokens: 1_720,
            },
            Step::Tool {
                tool: "Grep",
                target: "class DebtRow",
                output: "lib/settle/debt_row.dart:7:class DebtRow extends StatelessWidget {",
                millis: 400,
                tokens: 180,
            },
            Step::Edit {
                path: "lib/trips/trip_summary.dart",
                added: 8,
                removed: 1,
                diff: include_str!("text/trip_summary.diff"),
            },
        ],
        ending: Ending::Doing(&Step::Tool {
            tool: "Read",
            target: "test/trips/trip_summary_test.dart",
            output: "void main() {\n  testWidgets('shows the total of a trip', (tester) async {",
            millis: 700,
            tokens: 1_300,
        }),
    },
    Helper {
        role: "Implementer",
        task: "Stop a percent split at 100",
        seconds: 109,
        steps: &[
            Step::Tool {
                tool: "Read",
                target: "lib/split/split_controller.dart",
                output: "class SplitController extends ChangeNotifier {\n  SplitController(this._split, {required this.amount});",
                millis: 600,
                tokens: 1_240,
            },
            Step::Edit {
                path: "lib/split/split_controller.dart",
                added: 3,
                removed: 1,
                diff: include_str!("text/percent.diff"),
            },
        ],
        ending: Ending::Doing(&PERCENT_TESTS),
    },
    Helper {
        role: "Reviewer",
        task: "Look for other places that divide an amount",
        seconds: 91,
        steps: &[
            Step::Tool {
                tool: "Grep",
                target: "amount /",
                output: "lib/export/csv_export.dart:41:      row.add(expense.amount / expense.people.length);",
                millis: 500,
                tokens: 240,
            },
            Step::Tool {
                tool: "Read",
                target: "lib/export/csv_export.dart",
                output: "class CsvExport {\n  String of(Trip trip) {",
                millis: 600,
                tokens: 1_060,
            },
        ],
        ending: Ending::Doing(&Step::Tool {
            tool: "Grep",
            target: "expense.people",
            output: "lib/export/csv_export.dart:41:      row.add(expense.amount / expense.people.length);",
            millis: 500,
            tokens: 210,
        }),
    },
];

pub(super) const CUES: &[Cue] = &[
    Cue {
        after: 700,
        moves: &[Move::Ends(Who::Main)],
    },
    Cue {
        after: 900,
        moves: &[Move::Does(
            Who::Main,
            &Step::Say(
                "The sheet itself needs no change: the limit belongs to `SplitController`, and that part is already being tested.",
            ),
        )],
    },
    Cue {
        after: 1_400,
        moves: &[
            Move::Ends(Who::Helper(1)),
            Move::Reports(
                1,
                "A percent split stops at 100. The last person can take only what is left, and five tests cover it.",
            ),
            Move::Does(Who::Main, &Step::TaskDone(4)),
        ],
    },
    Cue {
        after: 1_200,
        moves: &[
            Move::Ends(Who::Helper(2)),
            Move::Reports(
                2,
                "One more place divides on its own: `csv_export.dart`, line 41. It exports equal shares for an uneven expense.",
            ),
        ],
    },
    Cue {
        after: 1_100,
        moves: &[
            Move::Ends(Who::Helper(0)),
            Move::Reports(
                0,
                "The trip summary lists who owes whom under the total, with a **Settled** button in every row.",
            ),
            Move::Does(Who::Main, &Step::TaskDone(3)),
        ],
    },
    Cue {
        after: 900,
        moves: &[
            Move::Begins(Who::Main, &CHECK),
            Move::Turns {
                status: AgentStatus::Working,
                activity: "Running flutter test",
            },
        ],
    },
    Cue {
        after: 2_600,
        moves: &[Move::Ends(Who::Main)],
    },
    Cue {
        after: 800,
        moves: &[
            Move::Does(
                Who::Main,
                &Step::Say(
                    "Uneven splits are done: weights, settle-up, the sheet, the summary and the percent limit. All 42 tests pass.\n\nOne thing is left for you to decide: the CSV export still divides evenly. Shall I fix it here or in a branch of its own?",
                ),
            ),
            Move::Turns {
                status: AgentStatus::ReadyForReview,
                activity: "Ready for review",
            },
        ],
    },
];

const CHECK: Step = Step::Gate {
    check: "tests",
    command: "flutter test",
    passed: true,
    verdict: "tests passed (42)",
    output: "00:11 +42: All tests passed!",
    millis: 11_000,
};
