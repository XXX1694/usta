use super::beat::{Beat, Cue, Ending, Helper, Move, Request, Role, Who};
use super::cast::HARBOR;
use crate::asked::AskedKind;
use crate::demo::script::Step;
use crate::session::{AgentStatus, PermissionMode};

pub(super) const KEY: u32 = 7;
const PLAN: &str = include_str!("text/drafts_plan.md");
const PLAN_TOOL: &str = "ExitPlanMode";
const PLAN_FILE: &str = "~/.claude/plans/offline-drafts.md";
const REPOSITORY: &str = "lib/expenses/expense_repository.dart";
const PROMPT: &str = "On a plane I lose every expense I add. Keep them on the phone and send them when the connection is back.";

const EXPLORED: &[Helper] = &[Helper {
    role: "Explore",
    task: "Read how an expense is saved",
    seconds: 47,
    steps: &[
        Step::Tool {
            tool: "Grep",
            target: "class ExpenseRepository",
            output: "lib/expenses/expense_repository.dart:14:class ExpenseRepository {",
            millis: 400,
            tokens: 160,
        },
        Step::Tool {
            tool: "Read",
            target: REPOSITORY,
            output: "class ExpenseRepository {\n  ExpenseRepository(this._api);\n\n  final ExpenseApi _api;",
            millis: 600,
            tokens: 1_920,
        },
        Step::Tool {
            tool: "Read",
            target: "lib/storage/box.dart",
            output: "abstract interface class Box<T> {\n  bool get isEmpty;\n  Iterable<T> get values;",
            millis: 500,
            tokens: 620,
        },
    ],
    ending: Ending::Reported(
        "`ExpenseRepository.save` goes straight to the API and throws without a connection. `Box` already keeps typed values on disk, so nothing new has to be added for storage.",
    ),
}];

const OPENING: &[Step] = &[Step::Say(
    "I'll look at how an expense is saved today and bring you a plan before I touch anything.",
)];

const BASE: Role = Role {
    key: KEY,
    project: HARBOR,
    title: "Offline queue for expense drafts",
    prompt: PROMPT,
    branch: "feature/offline-drafts",
    slot: Some(2),
    status: AgentStatus::NeedsYou,
    activity: Some("Waiting for an answer"),
    ..Role::CLAUDE
};

pub(super) const PLANNING: Role = Role {
    mode: PermissionMode::Plan,
    attention: Some("Plan ready for review"),
    context: 23_900,
    began: 420,
    heard: 52,
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(OPENING),
        Beat::Crew(EXPLORED),
        Beat::Play(&[Step::Say(
            "There is one place to change and storage is already there, so the plan is short.",
        )]),
        Beat::Request(Request {
            tool: PLAN_TOOL,
            detail: "Offline queue for expense drafts",
            kind: AskedKind::Plan,
            path: Some(PLAN_FILE),
            text: PLAN,
            always: "accepts every edit without asking for the rest of the session",
        }),
    ],
    cues: &[
        Cue {
            after: 900,
            moves: &[Move::Does(
                Who::Main,
                &Step::Say("Starting with the queue, then the repository."),
            )],
        },
        Cue {
            after: 1_300,
            moves: &[Move::Does(Who::Main, &QUEUE)],
        },
    ],
    ..BASE
};

const QUEUE: Step = Step::Edit {
    path: "lib/expenses/draft_queue.dart",
    added: 23,
    removed: 0,
    diff: include_str!("text/draft_queue.diff"),
};

const WROTE_THE_QUEUE: &[Step] = &[
    Step::Review {
        tool: PLAN_TOOL,
        detail: "Offline queue for expense drafts",
        kind: AskedKind::Plan,
        path: PLAN_FILE,
        text: PLAN,
        wait_millis: 0,
    },
    Step::TaskStart(0),
    Step::Say("Starting with the queue: it keeps drafts in the order they were made."),
    QUEUE,
    Step::Shell {
        command: "flutter test test/expenses/draft_queue_test.dart",
        output: "00:03 +4: All tests passed!",
        exit_code: 0,
        millis: 3_600,
    },
    Step::TaskDone(0),
    Step::TaskStart(1),
    Step::Say(
        "`DraftQueue` is ready. Now the repository uses it: without a connection a draft is queued, with one the queue is sent along.",
    ),
];

pub(super) const EDITING: Role = Role {
    mode: PermissionMode::Default,
    attention: Some("Allow Edit: lib/expenses/expense_repository.dart"),
    tasks: &[
        "Keep drafts on the phone",
        "Queue a draft without a connection",
        "Send the queue when the connection returns",
        "Show queued expenses in the trip",
    ],
    context: 38_200,
    began: 840,
    heard: 74,
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(OPENING),
        Beat::Crew(EXPLORED),
        Beat::Play(WROTE_THE_QUEUE),
        Beat::Request(Request {
            tool: "Edit",
            detail: REPOSITORY,
            kind: AskedKind::Change,
            path: Some(REPOSITORY),
            text: include_str!("text/repository_change.txt"),
            always: "accepts every edit without asking for the rest of the session",
        }),
    ],
    cues: &[
        Cue {
            after: 700,
            moves: &[Move::Does(
                Who::Main,
                &Step::Edit {
                    path: REPOSITORY,
                    added: 7,
                    removed: 1,
                    diff: include_str!("text/repository.diff"),
                },
            )],
        },
        Cue {
            after: 1_500,
            moves: &[
                Move::Does(Who::Main, &Step::TaskDone(1)),
                Move::Does(
                    Who::Main,
                    &Step::Say(
                        "A draft is queued without a connection now. Next, the way back online.",
                    ),
                ),
            ],
        },
    ],
    ..BASE
};

const OLD_QUEUE: &str = "rm -rf lib/offline/old_queue test/offline/old_queue";

pub(super) const DELETING: Role = Role {
    attention: Some("Allow Bash: rm -rf lib/offline/old_queue test/offline/old_queue"),
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(OPENING),
        Beat::Crew(EXPLORED),
        Beat::Play(WROTE_THE_QUEUE),
        Beat::Request(Request {
            tool: "Bash",
            detail: OLD_QUEUE,
            kind: AskedKind::Command,
            path: None,
            text: OLD_QUEUE,
            always: "allows commands that start with \"rm -rf\" without asking in this project",
        }),
    ],
    cues: &[Cue {
        after: 700,
        moves: &[Move::Does(
            Who::Main,
            &Step::Shell {
                command: OLD_QUEUE,
                output: "",
                exit_code: 0,
                millis: 300,
            },
        )],
    }],
    ..EDITING
};

pub(super) const MERGING: Role = Role {
    mode: PermissionMode::Auto,
    attention: Some("Allow Bash: gh pr merge 42 --squash"),
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(OPENING),
        Beat::Crew(EXPLORED),
        Beat::Play(WROTE_THE_QUEUE),
        Beat::Request(Request {
            tool: "Bash",
            detail: "gh pr merge 42 --squash",
            kind: AskedKind::Command,
            path: None,
            text: "gh pr merge 42 --squash",
            always: "allows commands that start with \"gh pr merge\" without asking in this project",
        }),
    ],
    cues: &[Cue {
        after: 700,
        moves: &[Move::Does(
            Who::Main,
            &Step::Shell {
                command: "gh pr merge 42 --squash",
                output: "Squashed and merged pull request #42",
                exit_code: 0,
                millis: 1_900,
            },
        )],
    }],
    ..EDITING
};

pub(super) const RESTARTING: Role = Role {
    mode: PermissionMode::Auto,
    attention: Some("Allow Bash: ssh harbor-web 'sudo systemctl restart harbor'"),
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(OPENING),
        Beat::Crew(EXPLORED),
        Beat::Play(WROTE_THE_QUEUE),
        Beat::Request(Request {
            tool: "Bash",
            detail: "ssh harbor-web 'sudo systemctl restart harbor'",
            kind: AskedKind::Command,
            path: None,
            text: "ssh harbor-web 'sudo systemctl restart harbor'",
            always: "allows commands that start with \"ssh harbor-web\" without asking in this project",
        }),
    ],
    cues: &[Cue {
        after: 700,
        moves: &[Move::Does(
            Who::Main,
            &Step::Shell {
                command: "ssh harbor-web 'sudo systemctl restart harbor'",
                output: "",
                exit_code: 0,
                millis: 2_400,
            },
        )],
    }],
    ..EDITING
};

pub(super) const SEEDING: Role = Role {
    mode: PermissionMode::Auto,
    attention: Some("Allow Bash: npm run seed"),
    text_by: &["devon"],
    beats: &[
        Beat::Prompt(PROMPT),
        Beat::Play(OPENING),
        Beat::Crew(EXPLORED),
        Beat::Play(WROTE_THE_QUEUE),
        Beat::Request(Request {
            tool: "Bash",
            detail: "npm run seed",
            kind: AskedKind::Command,
            path: None,
            text: "npm run seed",
            always: "allows commands that start with \"npm run seed\" without asking in this project",
        }),
    ],
    cues: &[Cue {
        after: 700,
        moves: &[Move::Does(
            Who::Main,
            &Step::Shell {
                command: "npm run seed",
                output: "Seeded 12 trips",
                exit_code: 0,
                millis: 1_600,
            },
        )],
    }],
    ..EDITING
};
