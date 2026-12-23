use super::beat::{Act, Beat, Cue, Hire, Move, Role, Who};
use super::cast::{ATLAS, HARBOR};
use super::receipts_steps::{read, runs, search};
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const MAIN: Who = Who::Main;
const ASKED: &str = "Move every screen to the new colours. Nothing may look different by accident.";
const ASKED_ONE: &str = "Why does the list of trips stutter when I scroll?";

const HIRED: [Hire; 15] = [
    Hire {
        id: "a4530325fed10a47b",
        name: None,
        role: "Explorer",
        task: "List every screen that uses the old colours",
    },
    Hire {
        id: "a3b5ba0837bbf1b3b",
        name: None,
        role: "Implementer",
        task: "Move the invoices",
    },
    Hire {
        id: "a677172a31659a2e5",
        name: None,
        role: "Implementer",
        task: "Move the customers",
    },
    Hire {
        id: "a40663e78da107079",
        name: None,
        role: "Implementer",
        task: "Move the settings",
    },
    Hire {
        id: "a3ba4a3a5d0b7c056",
        name: None,
        role: "Implementer",
        task: "Move the table of invoices",
    },
    Hire {
        id: "aef1515e22e00fd2d",
        name: None,
        role: "Implementer",
        task: "Move the filters of invoices",
    },
    Hire {
        id: "adbeb4c29d9936dae",
        name: None,
        role: "Implementer",
        task: "Move the page of one invoice",
    },
    Hire {
        id: "acb2ae33834aad033",
        name: None,
        role: "Implementer",
        task: "Move the list of customers",
    },
    Hire {
        id: "aa4e16432cbf2a54f",
        name: None,
        role: "Implementer",
        task: "Move the card of a customer",
    },
    Hire {
        id: "a26cd9bba602f26bf",
        name: None,
        role: "Implementer",
        task: "Move the import of customers",
    },
    Hire {
        id: "a0df16f263c2e71e5",
        name: None,
        role: "Implementer",
        task: "Move the profile",
    },
    Hire {
        id: "a10a29d223a6457d4",
        name: None,
        role: "Implementer",
        task: "Move the billing",
    },
    Hire {
        id: "a1948d33296c87009",
        name: None,
        role: "Docs-writer",
        task: "Write down how to use a colour",
    },
    Hire {
        id: "af6967e7893f57fd1",
        name: None,
        role: "Reviewer",
        task: "Compare the screens before and after",
    },
    Hire {
        id: "ae8a7f770d9106fd2",
        name: None,
        role: "Verifier",
        task: "Run the tests of every screen",
    },
];

const fn repaints(path: &'static str) -> Step {
    Step::Edit {
        path,
        added: 1,
        removed: 1,
        diff: "@@ -12 +12 @@\n-  color: #1a1a1a;\n+  color: var(--ink);",
    }
}

const TESTS_THE_FILTERS: Step = runs("npm test -- --run InvoiceFilters", "Tests  8 passed (8)");
const TESTS_THE_CARD: Step = runs("npm test -- --run CustomerCard", "Tests  5 passed (5)");
const TESTS_ALL: Step = runs("npm test -- --run", "Tests  214 passed (214)");
const READS_THE_PAGE: Step = read("src/features/invoices/InvoicePage.tsx");
const READS_THE_BILLING: Step = read("src/features/settings/Billing.tsx");
const READS_THE_TABLE: Step = read("src/features/invoices/InvoiceTable.tsx");

const AT_WORK: &[Act] = &[
    Act(0, Move::Hires(MAIN, &HIRED[0])),
    Act(6, Move::Does(Who::Helper(0), &search("#1a1a1a"))),
    Act(16, Move::Does(Who::Helper(0), &search("text-gray-"))),
    Act(
        30,
        Move::HandsIn(
            0,
            "41 places in 11 screens use a colour of their own. Invoices have 19 of them.",
            22_400,
        ),
    ),
    Act(36, Move::Hires(MAIN, &HIRED[1])),
    Act(37, Move::Hires(MAIN, &HIRED[2])),
    Act(38, Move::Hires(MAIN, &HIRED[3])),
    Act(39, Move::Hires(MAIN, &HIRED[12])),
    Act(48, Move::Hires(Who::Helper(1), &HIRED[4])),
    Act(49, Move::Hires(Who::Helper(1), &HIRED[5])),
    Act(50, Move::Hires(Who::Helper(1), &HIRED[6])),
    Act(52, Move::Hires(Who::Helper(2), &HIRED[7])),
    Act(53, Move::Hires(Who::Helper(2), &HIRED[8])),
    Act(54, Move::Hires(Who::Helper(2), &HIRED[9])),
    Act(56, Move::Hires(Who::Helper(3), &HIRED[10])),
    Act(57, Move::Hires(Who::Helper(3), &HIRED[11])),
    Act(
        64,
        Move::Does(
            Who::Helper(5),
            &read("src/features/invoices/InvoiceTable.tsx"),
        ),
    ),
    Act(
        65,
        Move::Does(
            Who::Helper(6),
            &read("src/features/invoices/InvoiceFilters.tsx"),
        ),
    ),
    Act(
        66,
        Move::Does(
            Who::Helper(7),
            &read("src/features/invoices/InvoicePage.tsx"),
        ),
    ),
    Act(
        67,
        Move::Does(
            Who::Helper(8),
            &read("src/features/customers/CustomerList.tsx"),
        ),
    ),
    Act(
        68,
        Move::Does(
            Who::Helper(9),
            &read("src/features/customers/CustomerCard.tsx"),
        ),
    ),
    Act(
        69,
        Move::Does(
            Who::Helper(10),
            &read("src/features/customers/CustomerImport.tsx"),
        ),
    ),
    Act(
        70,
        Move::Does(Who::Helper(11), &read("src/features/settings/Profile.tsx")),
    ),
    Act(
        70,
        Move::Does(Who::Helper(4), &read("src/theme/tokens.css")),
    ),
    Act(
        71,
        Move::Does(Who::Helper(12), &read("src/features/settings/Billing.tsx")),
    ),
    Act(
        78,
        Move::Does(
            Who::Helper(5),
            &repaints("src/features/invoices/InvoiceTable.tsx"),
        ),
    ),
    Act(
        81,
        Move::Does(
            Who::Helper(6),
            &repaints("src/features/invoices/InvoiceFilters.tsx"),
        ),
    ),
    Act(
        84,
        Move::Does(
            Who::Helper(7),
            &repaints("src/features/invoices/InvoicePage.tsx"),
        ),
    ),
    Act(
        87,
        Move::Does(
            Who::Helper(8),
            &repaints("src/features/customers/CustomerList.tsx"),
        ),
    ),
    Act(
        90,
        Move::Does(
            Who::Helper(9),
            &repaints("src/features/customers/CustomerCard.tsx"),
        ),
    ),
    Act(90, Move::Does(Who::Helper(4), &repaints("docs/colours.md"))),
    Act(
        93,
        Move::Does(
            Who::Helper(10),
            &repaints("src/features/customers/CustomerImport.tsx"),
        ),
    ),
    Act(
        96,
        Move::Does(
            Who::Helper(11),
            &repaints("src/features/settings/Profile.tsx"),
        ),
    ),
    Act(
        99,
        Move::Does(
            Who::Helper(12),
            &repaints("src/features/settings/Billing.tsx"),
        ),
    ),
    Act(
        104,
        Move::HandsIn(
            4,
            "One page: which colour to take for text, lines and grounds, with an example of each.",
            18_700,
        ),
    ),
    Act(
        106,
        Move::HandsIn(11, "The profile is moved, six places.", 21_300),
    ),
    Act(
        110,
        Move::HandsIn(
            5,
            "The table is moved, nine places. Its zebra rows use the new line colour.",
            34_100,
        ),
    ),
    Act(
        112,
        Move::HandsIn(8, "The list is moved, four places.", 19_800),
    ),
    Act(114, Move::Fails(10, "No connection to Claude")),
    Act(116, Move::Hires(MAIN, &HIRED[13])),
    Act(118, Move::Hires(MAIN, &HIRED[14])),
    Act(
        120,
        Move::Does(Who::Helper(9), &repaints("src/theme/tokens.css")),
    ),
    Act(
        122,
        Move::Does(Who::Helper(12), &repaints("src/theme/tokens.css")),
    ),
    Act(133, Move::Begins(Who::Helper(6), &TESTS_THE_FILTERS)),
    Act(134, Move::Begins(Who::Helper(7), &READS_THE_PAGE)),
    Act(135, Move::Begins(Who::Helper(9), &TESTS_THE_CARD)),
    Act(136, Move::Begins(Who::Helper(12), &READS_THE_BILLING)),
    Act(137, Move::Begins(Who::Helper(13), &READS_THE_TABLE)),
    Act(138, Move::Begins(Who::Helper(14), &TESTS_ALL)),
];

pub(super) const ROLE: Role = Role {
    key: 0x0e0a_0002,
    project: ATLAS,
    title: "New colours on every screen",
    prompt: ASKED,
    branch: "feature/colours",
    slot: Some(1),
    status: AgentStatus::Working,
    gate: GateStatus::NotRun,
    activity: Some("9 subagents working"),
    context: 58_300,
    began: 170,
    turn: 150,
    beats: &[Beat::Prompt(ASKED), Beat::Acts(AT_WORK)],
    cues: &[
        Cue {
            after: 1_000,
            moves: &[
                Move::Ends(Who::Helper(6)),
                Move::HandsIn(6, "The filters are moved, five places.", 23_900),
            ],
        },
        Cue {
            after: 1_000,
            moves: &[
                Move::Ends(Who::Helper(7)),
                Move::HandsIn(7, "The page is moved, five places.", 27_200),
                Move::HandsIn(
                    1,
                    "Invoices are moved: the table, the filters and the page.",
                    30_600,
                ),
            ],
        },
    ],
    ..Role::CLAUDE
};

const LOOKS: Hire = Hire {
    id: "a4530325fed10a47b",
    name: None,
    role: "Explorer",
    task: "Find what makes the list of trips slow",
};
const ONE: Who = Who::Helper(0);
const READS_THE_LIST: Step = read("lib/trips/trip_list.dart");

pub(super) const ALONE: Role = Role {
    key: 0x0e0a_0003,
    project: HARBOR,
    title: "The list of trips stutters",
    prompt: ASKED_ONE,
    branch: "main",
    status: AgentStatus::Working,
    gate: GateStatus::NotRun,
    activity: Some("1 subagent working"),
    context: 12_100,
    began: 60,
    turn: 48,
    beats: &[
        Beat::Prompt(ASKED_ONE),
        Beat::Acts(&[
            Act(0, Move::Hires(MAIN, &LOOKS)),
            Act(5, Move::Does(ONE, &search("ListView"))),
            Act(
                14,
                Move::Does(ONE, &runs("flutter run --profile", "Frame 31 ms")),
            ),
            Act(33, Move::Begins(ONE, &READS_THE_LIST)),
        ]),
    ],
    cues: &[Cue {
        after: 1_200,
        moves: &[
            Move::Ends(ONE),
            Move::HandsIn(
                0,
                "Every row reads its photo from disk while it is drawn, `trip_list.dart` line 48. That takes 18 of the 31 ms.",
                16_900,
            ),
        ],
    }],
    ..Role::CLAUDE
};
