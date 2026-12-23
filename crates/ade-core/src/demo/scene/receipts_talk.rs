use super::beat::{Act, Cue, Hire, Move, Who};
use super::receipts_steps::*;
use crate::demo::script::Step;
use crate::session::AgentStatus;

const MAIN: Who = Who::Main;
const STORAGE: Who = Who::Helper(0);
const FORM: Who = Who::Helper(1);
const UPLOAD: Who = Who::Helper(2);

const HIRED: [Hire; 3] = [
    Hire {
        id: "a1948d33296c87009",
        name: Some("storage"),
        role: "Implementer",
        task: "Keep receipts on the phone",
    },
    Hire {
        id: "af6967e7893f57fd1",
        name: Some("form"),
        role: "Implementer",
        task: "Add a receipt in the expense form",
    },
    Hire {
        id: "ae8a7f770d9106fd2",
        name: Some("upload"),
        role: "Implementer",
        task: "Send receipts when there is a network",
    },
];

const READS_THE_QUEUE: Step = read("lib/sync/sync_queue.dart");

pub(super) const AT_WORK: &[Act] = &[
    Act(0, Move::Hires(MAIN, &HIRED[0])),
    Act(1, Move::Hires(MAIN, &HIRED[1])),
    Act(2, Move::Hires(MAIN, &HIRED[2])),
    Act(6, Move::Does(STORAGE, &read("lib/expenses/expense.dart"))),
    Act(8, Move::Does(FORM, &read("lib/expenses/expense_form.dart"))),
    Act(15, Move::Does(UPLOAD, &search("SyncQueue"))),
    Act(28, Move::Does(STORAGE, &STORE)),
    Act(
        44,
        Move::Writes {
            by: UPLOAD,
            to: STORAGE,
            line: "Where does a photo wait until it is sent?",
            text: "I send receipts from the queue. Where does a photo wait until then, and how do I get it by the id of an expense?",
            wakes: false,
        },
    ),
    Act(
        58,
        Move::Writes {
            by: STORAGE,
            to: UPLOAD,
            line: "In receipts/, ask ReceiptStore.of(expense)",
            text: "Photos wait in receipts/ under the id of the expense. ReceiptStore.of(expense) gives the file, or null when it was removed.",
            wakes: false,
        },
    ),
    Act(66, Move::Does(FORM, &FIELD)),
    Act(72, Move::Begins(UPLOAD, &READS_THE_QUEUE)),
    Act(74, Move::Begins(STORAGE, &TESTS_THE_STORE)),
    Act(80, Move::Begins(FORM, &TESTS_THE_FORM)),
];

pub(super) const CUES: &[Cue] = &[
    Cue {
        after: 900,
        moves: &[Move::Ends(STORAGE), Move::HandsIn(0, STORED, 48_200)],
    },
    Cue {
        after: 1_200,
        moves: &[
            Move::Ends(FORM),
            Move::Writes {
                by: FORM,
                to: STORAGE,
                line: "Does a removed expense keep its photo?",
                text: "When somebody removes an expense and takes it back, is its photo still there?",
                wakes: true,
            },
        ],
    },
    Cue {
        after: 1_200,
        moves: &[
            Move::HandsIn(
                0,
                "The photo goes with the expense, and comes back with it for ten seconds.",
                51_000,
            ),
            Move::HandsIn(1, SHOWN, 61_900),
        ],
    },
    Cue {
        after: 1_300,
        moves: &[
            Move::Ends(UPLOAD),
            Move::Begins(UPLOAD, &SENDS),
            Move::Ends(UPLOAD),
            Move::HandsIn(2, SENT, 57_400),
            Move::Turns {
                status: AgentStatus::ReadyForReview,
                activity: "Ready for review",
            },
        ],
    },
];
