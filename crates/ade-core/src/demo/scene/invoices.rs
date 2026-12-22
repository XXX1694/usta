use super::beat::{Beat, Cue, Ending, Helper, Move, Request, Role, Who};
use super::cast::ATLAS;
use crate::asked::AskedKind;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const COMMAND: &str = include_str!("text/invoices_command.sh");
const FIRST_LINE: &str = "npm install @tanstack/react-virtual@3.13.12 --save-exact";

const ATTENTION: &str = "Allow Bash: npm install @tanstack/react-virtual@3.13.12 --save-exact";

const LOOKING: &[Step] = &[
    Step::Say("I'll measure the table first, then look at how the rows and the header are built."),
    Step::Tool {
        tool: "Read",
        target: "src/features/invoices/InvoiceTable.tsx",
        output: "export function InvoiceTable({ invoices }: Props) {\n  return (\n    <table className=\"invoice-table\">\n      <InvoiceHeader columns={columns} onSort={sort} />",
        millis: 600,
        tokens: 2_710,
    },
    Step::Tool {
        tool: "Read",
        target: "src/features/invoices/InvoiceHeader.tsx",
        output: "export function InvoiceHeader({ columns, onSort }: Props) {\n  return (\n    <thead>",
        millis: 500,
        tokens: 1_180,
    },
    Step::Shell {
        command: "node scripts/bench-table.mjs --rows 2416",
        output: "2416 rows · 48.2 ms per frame",
        exit_code: 0,
        millis: 6_200,
    },
    Step::Say(include_str!("text/invoices_found.md")),
];

const WANTS: Request = Request {
    tool: "Bash",
    detail: FIRST_LINE,
    kind: AskedKind::Command,
    path: None,
    text: COMMAND,
    always: "allows commands that start with \"npm install\" without asking in this project",
};

const HEADER: Helper = Helper {
    role: "Implementer",
    task: "Pin the header and resize the columns",
    seconds: 214,
    steps: &[
        Step::Tool {
            tool: "Grep",
            target: "ResizeHandle",
            output: "src/components/ResizeHandle.tsx:9:export function ResizeHandle({ label, width, onDrag }: Props) {",
            millis: 400,
            tokens: 160,
        },
        Step::Edit {
            path: "src/features/invoices/InvoiceHeader.tsx",
            added: 12,
            removed: 4,
            diff: include_str!("text/invoice_header.diff"),
        },
        Step::Edit {
            path: "src/features/invoices/useColumnWidths.ts",
            added: 16,
            removed: 0,
            diff: include_str!("text/column_widths.diff"),
        },
        Step::Shell {
            command: "npm test -- --run InvoiceHeader",
            output: "Tests  6 passed (6)",
            exit_code: 0,
            millis: 3_800,
        },
    ],
    ending: Ending::Reported(
        "The header stays pinned and every column has a handle. Widths are kept in `localStorage` and never go under 64 px.",
    ),
};

const ROWS: Helper = Helper {
    role: "Implementer",
    task: "Render only the rows in sight",
    seconds: 238,
    steps: &[
        Step::Tool {
            tool: "Read",
            target: "src/features/invoices/InvoiceRow.tsx",
            output: "export function InvoiceRow({ invoice }: Props) {\n  return (\n    <tr>",
            millis: 500,
            tokens: 940,
        },
        Step::Tool {
            tool: "Read",
            target: "package.json",
            output: "{\n  \"name\": \"atlas-web\",\n  \"version\": \"4.12.0\",",
            millis: 300,
            tokens: 1_020,
        },
    ],
    ending: Ending::Asking(WANTS),
};

const CREW: &[Helper] = &[HEADER, ROWS];

const CREW_AT_WORK: &[Helper] = &[
    HEADER,
    Helper {
        ending: Ending::Doing(&LAST_READ),
        ..ROWS
    },
];

const LAST_READ: Step = Step::Tool {
    tool: "Read",
    target: "package-lock.json",
    output: "{\n  \"name\": \"atlas-web\",",
    millis: 300,
    tokens: 620,
};

const INSTALL: Step = Step::Shell {
    command: COMMAND,
    output: "added 2 packages, and audited 1184 packages in 3s\nfound 0 vulnerabilities\n10000 rows · 6.1 ms per frame",
    exit_code: 0,
    millis: 9_000,
};

const CUES_FROM_THE_ASKING: &[Cue] = &[
    Cue {
        after: 700,
        moves: &[Move::Asks(1, &WANTS, ATTENTION)],
    },
    BEGINS,
    ENDS,
    EDITS,
    REPORTS,
];

const BEGINS: Cue = Cue {
    after: 700,
    moves: &[Move::Begins(Who::Helper(1), &INSTALL)],
};

const ENDS: Cue = Cue {
    after: 2_400,
    moves: &[Move::Ends(Who::Helper(1))],
};

const EDITS: Cue = Cue {
    after: 900,
    moves: &[Move::Does(
        Who::Helper(1),
        &Step::Edit {
            path: "src/features/invoices/InvoiceTable.tsx",
            added: 23,
            removed: 8,
            diff: include_str!("text/invoice_rows.diff"),
        },
    )],
};

const REPORTS: Cue = Cue {
    after: 1_300,
    moves: &[
        Move::Reports(
            1,
            "About 30 rows are in the page at a time. One frame takes 6.1 ms with 10,000 invoices.",
        ),
        Move::Does(Who::Main, &Step::TaskDone(1)),
        Move::Does(Who::Main, &Step::TaskDone(2)),
    ],
};

const CUES: &[Cue] = &[BEGINS, ENDS, EDITS, REPORTS];

pub(super) const ROLE: Role = Role {
    key: 3,
    project: ATLAS,
    title: "Invoice table: sticky header and column resize",
    prompt: "The invoice table janks past 2,000 rows. Virtualise it, keep the header pinned and let people resize columns.",
    branch: "feature/invoice-table",
    slot: Some(1),
    mode: crate::session::PermissionMode::Default,
    status: AgentStatus::NeedsYou,
    gate: GateStatus::NotRun,
    activity: Some("Waiting for an answer"),
    attention: Some(ATTENTION),
    tasks: &[
        "Pin the header, resize the columns",
        "Render only the rows in sight",
        "Measure again with 10,000 rows",
    ],
    context: 41_800,
    began: 1_260,
    heard: 96,
    beats: &[
        Beat::Prompt(
            "The invoice table janks past 2,000 rows. Virtualise it, keep the header pinned and let people resize columns.",
        ),
        Beat::Play(LOOKING),
        Beat::Crew(CREW),
        Beat::Play(&[Step::TaskDone(0), Step::TaskStart(1)]),
    ],
    cues: CUES,
    ..Role::CLAUDE
};

pub(super) const BEFORE_ASKING: Role = Role {
    status: AgentStatus::Working,
    activity: Some("2 subagents are working"),
    attention: None,
    beats: &[
        Beat::Prompt(ROLE.prompt),
        Beat::Play(LOOKING),
        Beat::Crew(CREW_AT_WORK),
        Beat::Play(&[Step::TaskDone(0), Step::TaskStart(1)]),
    ],
    cues: CUES_FROM_THE_ASKING,
    ..ROLE
};
