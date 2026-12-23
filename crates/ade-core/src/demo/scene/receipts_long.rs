use super::beat::{Act, Cue, Hire, Move, Request, Who};
use super::receipts_steps::{STORE, TESTS_THE_FORM, read};
use crate::asked::AskedKind;
use crate::demo::script::Step;
use crate::session::AgentStatus;

const MAIN: Who = Who::Main;
const KEEPS: Who = Who::Helper(0);
const QUEUE: Who = Who::Helper(2);
const CHECKS: Who = Who::Helper(3);

const HIRED: [Hire; 4] = [
    Hire {
        id: "a1948d33296c87101",
        name: None,
        role: "Implementer",
        task: "Проверить, что чеки без сети остаются на телефоне и не теряются после перезапуска",
    },
    Hire {
        id: "a1948d33296c87102",
        name: None,
        role: "Implementer",
        task: "Добавить чек в форму расхода",
    },
    Hire {
        id: "a1948d33296c87103",
        name: None,
        role: "Implementer",
        task: "Stop SynchronisationQueueOfUnsentReceiptsForExpensesWithoutConnection after ten attempts",
    },
    Hire {
        id: "a1948d33296c87104",
        name: None,
        role: "Verifier",
        task: "Запустить тесты",
    },
];

const LONG_COMMAND: Request = Request {
    tool: "Bash",
    detail: "flutter pub add image_cropper image_picker flutter_image_compress --hosted-url https://packages.example.dev --dry-run",
    kind: AskedKind::Command,
    text: "flutter pub add image_cropper image_picker flutter_image_compress --hosted-url https://packages.example.dev --dry-run",
    path: None,
    always: "allows commands that start with \"flutter pub add\" without asking in this project",
};

pub(super) const AT_WORK: &[Act] = &[
    Act(0, Move::Hires(MAIN, &HIRED[0])),
    Act(1, Move::Hires(MAIN, &HIRED[1])),
    Act(2, Move::Hires(MAIN, &HIRED[2])),
    Act(20, Move::Does(KEEPS, &STORE)),
    Act(41, Move::Hires(MAIN, &HIRED[3])),
    Act(
        58,
        Move::Writes {
            by: MAIN,
            to: KEEPS,
            line: "Фото лежат в receipts/, имя файла это номер расхода",
            text: "Фото лежат в receipts/, имя файла это номер расхода.",
            wakes: false,
        },
    ),
    Act(
        70,
        Move::HandsIn(
            0,
            "Чеки остаются на телефоне. Хранилище держит по одному фото на расход и забывает его вместе с расходом, семь тестов это проверяют.",
            48_200,
        ),
    ),
    Act(
        81,
        Move::Fails(
            3,
            "The simulator of the tests did not start within two minutes, its log ends in the middle of a line",
        ),
    ),
    Act(84, Move::Does(QUEUE, &read("lib/sync/sync_queue.dart"))),
    Act(90, Move::Begins(QUEUE, &TESTS_THE_FORM)),
    Act(
        96,
        Move::Asks(
            1,
            &LONG_COMMAND,
            "Allow Bash: flutter pub add image_cropper",
        ),
    ),
];

const LONG_CHECK: &str = "Check of the form, the storage and the queue against the task. No files edited, no commits.\n\n**Test output** (`flutter test`, exit 0):\n\n```\n00:00 +0: receipts stay after a restart\n00:04 +18: the form keeps a photo\n00:12 +51: All tests passed!\n```\n\n**Edge case 1: a photo without a network**\n\n- `ReceiptStore.of(expense)` gives the file before and after a restart\n- the queue holds one entry and asks for no second one\n- a removed expense takes its photo with it\n\n**Edge case 2: ten attempts**\n\n- the queue stops after ten and says why\n- a new network starts it again from one\n\nNothing I checked contradicts the task.";

pub(super) const CUES: &[Cue] = &[
    Cue {
        after: 900,
        moves: &[
            Move::HandsIn(1, "Чек можно добавить из камеры и из галереи.", 61_900),
            Move::Ends(QUEUE),
            Move::HandsIn(
                2,
                "The queue stops after ten attempts and says why.",
                44_100,
            ),
        ],
    },
    Cue {
        after: 900,
        moves: &[Move::Writes {
            by: MAIN,
            to: CHECKS,
            line: "Попробуй ещё раз",
            text: "Симулятор поднялся, запусти тесты ещё раз.",
            wakes: true,
        }],
    },
    Cue {
        after: 1_400,
        moves: &[
            Move::HandsIn(3, LONG_CHECK, 52_300),
            Move::Does(MAIN, &Step::Say("Чеки готовы, все тесты зелёные.")),
            Move::Turns {
                status: AgentStatus::ReadyForReview,
                activity: "Ready for review",
            },
        ],
    },
];
