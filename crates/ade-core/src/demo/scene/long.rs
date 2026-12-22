use super::beat::{Beat, Ending, Helper, Role};
use super::cast::HARBOR;
use super::{invoices, offline, sign_in, splits};
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const fn read(target: &'static str) -> Step {
    Step::Tool {
        tool: "Read",
        target,
        output: "import 'package:harbor/money/money.dart';\n\nfinal class Trip {\n  const Trip({required this.expenses, required this.rates});",
        millis: 500,
        tokens: 1_100,
    }
}

const fn grep(target: &'static str) -> Step {
    Step::Tool {
        tool: "Grep",
        target,
        output: "lib/trips/csv_export.dart:41:    final share = expense.amount / expense.people.length;",
        millis: 400,
        tokens: 600,
    }
}

const fn ran(command: &'static str, output: &'static str, exit_code: i32) -> Step {
    Step::Shell {
        command,
        output,
        exit_code,
        millis: 2_400,
    }
}

const SEARCHING: &[Step] = &[
    Step::Say("Сначала найду каждое место, где сумма делится, а потом возьмусь за сам экспорт."),
    grep("people.length"),
    grep("amount /"),
    grep("rounded"),
    read("lib/trips/csv_export.dart"),
    read("lib/trips/trip.dart"),
    read("lib/trips/trip_menu.dart"),
    read("lib/money/rates.dart"),
    read("lib/split/split.dart"),
    read("lib/widgets/bottom_sheet.dart"),
    read("test/trips/csv_export_test.dart"),
    ran(
        "git log --oneline -6 -- lib/trips/csv_export.dart",
        "a1b9c02 CSV: keep the order of expenses\n77ce410 First CSV export",
        0,
    ),
    ran(
        "flutter test test/trips/csv_export_test.dart",
        "00:02 +3 -1: a trip of three adds up [E]\n  Expected: 100.00\n    Actual: 99.99",
        1,
    ),
    Step::Think("The export divides on its own, line 41"),
    Step::Say(
        "Нашёл: `csv_export.dart` делит сам на строке 41, и на троих теряет цент. Больше никто мимо `Split` не считает. Экспорт перепишу целиком, старый файл уйдёт. Части не пересекаются, поэтому пятеро работают сразу.",
    ),
];

const fn helper(
    role: &'static str,
    task: &'static str,
    seconds: u32,
    said: &'static str,
) -> Helper {
    Helper {
        role,
        task,
        seconds,
        steps: STEPS,
        ending: Ending::Reported(said),
    }
}

const STEPS: &[Step] = &[
    read("lib/split/split.dart"),
    read("lib/trips/trip.dart"),
    Step::Edit {
        path: "lib/export/trip_export.dart",
        added: 38,
        removed: 0,
        diff: include_str!("text/split_sheet.diff"),
    },
    ran(
        "flutter test test/export",
        "00:03 +12: All tests passed!",
        0,
    ),
];

const PARTS: &[Helper] = &[
    helper(
        "Planner",
        "Lay out the export in parts",
        48,
        "Four parts that share one stream of rows; the order of work does not matter.",
    ),
    helper(
        "Implementer",
        "Turn a trip into rows of shares",
        212,
        "`TripExport.rows` yields one row a share, straight from `Split.weigh`. Twelve tests, one of them on 400 expenses.",
    ),
    helper(
        "Implementer",
        "Write CSV as a stream",
        164,
        "RFC 4180 with quotes and line breaks inside a field. Memory stays flat on a long trip.",
    ),
    helper(
        "Implementer",
        "Draw the PDF in an isolate",
        391,
        "Who owes whom first, then the expenses by day. A day's heading is repeated on a new page.",
    ),
    helper(
        "ui-designer",
        "A sheet to choose the format",
        97,
        "Two rows, no preview: the choice is made in one tap and the sheet closes by itself.",
    ),
    helper(
        "gpui-researcher",
        "How isolates pass bytes without copying",
        73,
        "`TransferableTypedData` moves the page, a copy of 2 MB would cost 6 ms.",
    ),
    helper(
        "reviewer",
        "Look for other places that divide an amount",
        122,
        "None left. `trip_summary.dart` formats a share, it does not count one.",
    ),
    helper(
        "qa",
        "Export three trips on the phone",
        268,
        "Lisbon, Almaty and the synthetic one open in Numbers and Preview, the totals match the app to the cent.",
    ),
];

const PROVING: &[Step] = &[
    Step::Gate {
        check: "analyze",
        command: "flutter analyze",
        passed: false,
        verdict: "analyze failed",
        output: "info • Unused import: 'dart:io' • lib/export/csv_writer.dart:3:8 • unused_import\n1 issue found. (ran in 3.0s)",
        millis: 3_000,
    },
    Step::Edit {
        path: "lib/export/csv_writer.dart",
        added: 0,
        removed: 1,
        diff: include_str!("text/settle_test.diff"),
    },
    Step::Gate {
        check: "analyze",
        command: "flutter analyze",
        passed: true,
        verdict: "analyze passed",
        output: "Analyzing harbor_app...\nNo issues found! (ran in 3.1s)",
        millis: 3_100,
    },
    Step::Gate {
        check: "tests",
        command: "flutter test",
        passed: true,
        verdict: "tests passed (74)",
        output: "00:14 +74: All tests passed!",
        millis: 14_000,
    },
    Step::Say(include_str!("text/long_report.md")),
];

const LIVE: &[Helper] = &[
    Helper {
        role: "Implementer",
        task: "Write names without “(you)” in the file",
        seconds: 62,
        steps: &[
            read("lib/people/person.dart"),
            read("lib/export/csv_writer.dart"),
        ],
        ending: Ending::Doing(&ran("flutter test test/export/csv_writer_test.dart", "", 0)),
    },
    Helper {
        role: "Implementer",
        task: "Замерить экспорт на телефоне трёхлетней давности, на поездке в 400 расходов",
        seconds: 58,
        steps: &[read("lib/export/pdf_writer.dart")],
        ending: Ending::Doing(&ran(
            "flutter drive --profile --driver test_driver/export.dart",
            "",
            0,
        )),
    },
    Helper {
        role: "docs-writer",
        task: "Describe the two formats in the help",
        seconds: 31,
        steps: &[],
        ending: Ending::Doing(&read("docs/help/export.md")),
    },
];

pub(super) const ROLE: Role = Role {
    key: 13,
    project: HARBOR,
    title: "Экспорт поездки в CSV и PDF, один делитель на всё приложение",
    prompt: "Сделай, пожалуйста, экспорт поездки.",
    branch: "feature/trip-export",
    slot: Some(3),
    status: AgentStatus::Working,
    gate: GateStatus::Passed,
    activity: Some("Reading export_menu.dart"),
    tasks: &[
        "Find every place that divides an amount",
        "Turn a trip into rows of shares",
        "Write CSV as a stream",
        "Draw the PDF in an isolate",
        "Choose the format in one sheet",
        "Remove csv_export.dart",
        "Write names without “(you)” in the file",
        "Measure on an old phone",
        "Describe the two formats in the help",
        "Ask for a review",
    ],
    context: 164_000,
    began: 21_600,
    turn: 71,
    beats: &[
        Beat::Retold(&splits::ROLE),
        Beat::Retold(&offline::EDITING),
        Beat::Retold(&invoices::ROLE),
        Beat::Retold(&sign_in::CHECKING),
        Beat::Prompt(include_str!("text/long_brief.md")),
        Beat::Play(SEARCHING),
        Beat::Crew(PARTS),
        Beat::Play(PROVING),
        Beat::Prompt("Без «(вы)», согласен. Ещё замерь на старом телефоне."),
        Beat::Play(&[
            Step::TaskDone(0),
            Step::TaskDone(1),
            Step::TaskDone(2),
            Step::TaskDone(3),
            Step::TaskDone(4),
            Step::TaskDone(5),
            Step::TaskStart(6),
            Step::Say("Делаю оба дела сразу, и заодно справку: она всё ещё описывает старый файл."),
        ]),
        Beat::Crew(LIVE),
        Beat::Doing(&read("lib/trips/export_menu.dart")),
    ],
    ..Role::CLAUDE
};
