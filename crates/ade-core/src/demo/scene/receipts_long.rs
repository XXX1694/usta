use super::beat::{Act, Cue, Hire, Move, Request, Who};
use super::receipts_steps::{STORE, TESTS_THE_FORM, read};
use crate::asked::AskedKind;

const MAIN: Who = Who::Main;
const KEEPS: Who = Who::Helper(0);
const QUEUE: Who = Who::Helper(2);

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

pub(super) const CUES: &[Cue] = &[Cue {
    after: 900,
    moves: &[Move::HandsIn(
        1,
        "Чек можно добавить из камеры и из галереи.",
        61_900,
    )],
}];
