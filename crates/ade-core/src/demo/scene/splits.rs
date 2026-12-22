use super::beat::{Beat, Role};
use super::cast::HARBOR;
use super::splits_crew::{CUES, FINISHED, RUNNING};
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const FAILED: &str = "00:07 +30 -1: test/settle/settle_up_test.dart: three people share 100.00 [E]\n  Expected: Money:<66.67>\n    Actual: Money:<66.66>\n00:09 +30 -1: Some tests failed.";

const LOOKING: &[Step] = &[
    Step::Say(
        "I'll look at where a split is stored and at every place that divides an amount, then tell you what an uneven one would break.",
    ),
    Step::Tool {
        tool: "Grep",
        target: "people.length",
        output: "lib/expenses/expense.dart:18:  Money get share => amount / people.length;\nlib/settle/settle_up.dart:23:      final share = expense.share.rounded;\nlib/trips/trip_summary.dart:24:          Text('${trip.people.length} people'),",
        millis: 700,
        tokens: 820,
    },
    Step::Tool {
        tool: "Read",
        target: "lib/expenses/expense.dart",
        output: "class Expense {\n  const Expense({\n    required this.id,\n    required this.amount,\n    required this.payer,\n    required this.people,\n  });\n\n  Money get share => amount / people.length;\n}",
        millis: 600,
        tokens: 1_480,
    },
    Step::Tool {
        tool: "Read",
        target: "lib/settle/settle_up.dart",
        output: "class SettleUp {\n  Map<PersonId, Money> balances(Iterable<Expense> expenses) {\n    final balances = <PersonId, Money>{};\n    for (final expense in expenses) {\n      final share = expense.share.rounded;",
        millis: 600,
        tokens: 2_260,
    },
    Step::Tool {
        tool: "Read",
        target: "lib/expenses/expense_form.dart",
        output: "class _ExpenseFormState extends State<ExpenseForm> {\n  final _amount = MoneyController();\n  Set<PersonId> _people = {};",
        millis: 700,
        tokens: 3_040,
    },
    Step::Shell {
        command: "git log --oneline -4 -- lib/settle",
        output: "8c1f0de Settle up: skip archived trips\n51b7a92 Settle up: group debts by person\n0d9e4c3 Round shares to cents\na77310b First version of settle up",
        exit_code: 0,
        millis: 300,
    },
    Step::Say(include_str!("text/splits_found.md")),
];

const AFTER_THE_PAIR: &[Step] = &[
    Step::TaskDone(0),
    Step::TaskDone(1),
    Step::Gate {
        check: "tests",
        command: "flutter test",
        passed: false,
        verdict: "tests failed (1 of 31)",
        output: FAILED,
        millis: 9_400,
    },
    Step::Say(
        "One test in `settle_up_test.dart` still expects the lost cent: 66.67 for the person who paid 100.00. The code is right and the test is not, so I'm changing the test and adding a check that a trip adds up to zero.",
    ),
    Step::Edit {
        path: "test/settle/settle_up_test.dart",
        added: 2,
        removed: 1,
        diff: include_str!("text/settle_test.diff"),
    },
    Step::Gate {
        check: "tests",
        command: "flutter test",
        passed: true,
        verdict: "tests passed (31)",
        output: "00:09 +31: All tests passed!",
        millis: 9_100,
    },
    Step::Say(
        "All 31 pass. Weights and settle-up are done, the form is next: tell me if you want something special there.",
    ),
];

const FORM: &[Step] = &[
    Step::TaskStart(2),
    Step::Tool {
        tool: "Read",
        target: "lib/widgets/total_bar.dart",
        output: "class TotalBar extends StatelessWidget {\n  const TotalBar({required this.left, super.key});\n  final Money left;",
        millis: 500,
        tokens: 640,
    },
    Step::Edit {
        path: "lib/split/split_sheet.dart",
        added: 38,
        removed: 0,
        diff: include_str!("text/split_sheet.diff"),
    },
    Step::Edit {
        path: "lib/expenses/expense_form.dart",
        added: 6,
        removed: 1,
        diff: include_str!("text/expense_form.diff"),
    },
    Step::Shell {
        command: "flutter test test/split",
        output: "00:04 +9: All tests passed!",
        exit_code: 0,
        millis: 4_600,
    },
    Step::TaskDone(2),
    Step::Gate {
        check: "analyze",
        command: "flutter analyze",
        passed: true,
        verdict: "analyze passed",
        output: "Analyzing harbor_app...\nNo issues found! (ran in 3.4s)",
        millis: 3_400,
    },
    Step::Say(include_str!("text/splits_sheet.md")),
];

const LAST_PART: &[Step] = &[
    Step::TaskStart(3),
    Step::TaskStart(4),
    Step::Say(
        "What is left falls into three parts that never touch the same file, so they run at once. Meanwhile I'm reading `SplitSheet` again with the percent limit in mind.",
    ),
];

pub(super) const ROLE: Role = Role {
    key: 1,
    project: HARBOR,
    title: "Uneven splits for shared expenses",
    prompt: "When three of us share a taxi and one pays, the app splits it evenly.",
    branch: "feature/uneven-splits",
    slot: Some(1),
    status: AgentStatus::Working,
    gate: GateStatus::Passed,
    activity: Some("Reading split_sheet.dart"),
    tasks: &[
        "Keep a weight for every person in a split",
        "Round once, the payer takes the remainder",
        "Choose the split in the expense form",
        "Show who owes what in the trip summary",
        "Stop a percent split at 100",
    ],
    context: 86_400,
    began: 2_880,
    turn: 134,
    beats: &[
        Beat::Prompt(
            "When three of us share a taxi and one pays, the app splits it evenly. That is wrong for half of our trips. How is a split stored today, and what would break if it were uneven?",
        ),
        Beat::Play(LOOKING),
        Beat::Prompt(
            "Хорошо, делаем четыре варианта: поровну, по долям, по суммам и по процентам. Остаток от округления пусть получает тот, кто платил. Покажи, как это посчитается на 100 € на троих.",
        ),
        Beat::Play(&[
            Step::TaskStart(0),
            Step::TaskStart(1),
            Step::Say(include_str!("text/splits_counted.md")),
        ]),
        Beat::Crew(FINISHED),
        Beat::Play(AFTER_THE_PAIR),
        Beat::Prompt(
            "Good catch on the test. For the form: one sheet with four tabs, and what is left to hand out should always be visible.",
        ),
        Beat::Play(FORM),
        Beat::Prompt("Finish the trip summary, and make sure percents can't go over 100."),
        Beat::Play(LAST_PART),
        Beat::Crew(RUNNING),
        Beat::Doing(&Step::Tool {
            tool: "Read",
            target: "lib/split/split_sheet.dart",
            output: "class SplitSheet extends StatelessWidget {\n  const SplitSheet({required this.controller, super.key});\n\n  final SplitController controller;",
            millis: 900,
            tokens: 1_900,
        }),
    ],
    cues: CUES,
    ..Role::CLAUDE
};
