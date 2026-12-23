use super::beat::{Act, Cue, Hire, Move, Who};
use super::receipts_steps::*;
use crate::demo::script::Step;
use crate::session::AgentStatus;

const MAIN: Who = Who::Main;
const STORAGE: Who = Who::Helper(0);
const FORM: Who = Who::Helper(1);
const UPLOAD: Who = Who::Helper(2);
const VERIFIER: Who = Who::Helper(3);

const HIRED: [Hire; 4] = [
    Hire {
        id: "a1948d33296c87009",
        name: None,
        role: "Implementer",
        task: "Keep receipts on the phone",
    },
    Hire {
        id: "af6967e7893f57fd1",
        name: None,
        role: "Implementer",
        task: "Add a receipt in the expense form",
    },
    Hire {
        id: "ae8a7f770d9106fd2",
        name: None,
        role: "Implementer",
        task: "Send receipts when there is a network",
    },
    Hire {
        id: "a21c402364f9572b8",
        name: None,
        role: "Verifier",
        task: "Check the parts together",
    },
];

pub(super) const AT_WORK: &[Act] = &[
    Act(0, Move::Hires(MAIN, &HIRED[0])),
    Act(1, Move::Hires(MAIN, &HIRED[1])),
    Act(2, Move::Hires(MAIN, &HIRED[2])),
    Act(6, Move::Does(STORAGE, &read("lib/expenses/expense.dart"))),
    Act(7, Move::Does(UPLOAD, &search("SyncQueue"))),
    Act(8, Move::Does(FORM, &read("lib/expenses/expense_form.dart"))),
    Act(15, Move::Does(UPLOAD, &read("lib/sync/sync_queue.dart"))),
    Act(19, Move::Does(FORM, &search("ImagePicker"))),
    Act(28, Move::Does(STORAGE, &STORE)),
    Act(52, Move::Does(FORM, &FIELD)),
    Act(58, Move::Does(STORAGE, &RECEIPT_IN_EXPENSE)),
    Act(74, Move::Does(STORAGE, &TESTS_THE_STORE)),
    Act(84, Move::HandsIn(0, STORED, 48_200)),
    Act(
        88,
        Move::Writes {
            by: MAIN,
            to: UPLOAD,
            line: "Photos wait in receipts/, take them from ReceiptStore",
            text: "Storage is done. Photos wait in receipts/ under the id of the expense. ReceiptStore.of(expense) gives the file, or null when it was removed.",
            wakes: false,
        },
    ),
    Act(94, Move::Does(FORM, &COPY_IN_EXPENSE)),
    Act(97, Move::Does(UPLOAD, &SENDS)),
    Act(104, Move::Hires(MAIN, &HIRED[3])),
    Act(
        110,
        Move::Does(VERIFIER, &read("lib/receipts/receipt_store.dart")),
    ),
    Act(116, Move::Begins(UPLOAD, &TESTS_THE_QUEUE)),
    Act(119, Move::Begins(FORM, &TESTS_THE_FORM)),
    Act(123, Move::Begins(VERIFIER, &READS_THE_UPLOAD)),
];

const READS_THE_UPLOAD: Step = read("lib/sync/receipt_upload.dart");

pub(super) const CUES: &[Cue] = &[
    Cue {
        after: 900,
        moves: &[Move::Ends(VERIFIER), Move::Begins(VERIFIER, &BIG_PHOTO)],
    },
    Cue {
        after: 1_300,
        moves: &[
            Move::Ends(FORM),
            Move::Asks(1, &CROPPER, ASKS_FOR_THE_CROPPER),
        ],
    },
    Cue {
        after: 1_100,
        moves: &[Move::Ends(VERIFIER), Move::HandsIn(3, FAULT, 31_500)],
    },
    Cue {
        after: 1_400,
        moves: &[Move::Ends(UPLOAD), Move::Fails(2, "Claude is overloaded")],
    },
    Cue {
        after: 1_300,
        moves: &[Move::Writes {
            by: MAIN,
            to: UPLOAD,
            line: "Go on where you stopped, and keep photos under 10 MB",
            text: "The server cut you off. Go on where you stopped. A photo over 10 MB never leaves the queue: make it smaller first, and give up with a reason when that fails.",
            wakes: true,
        }],
    },
    Cue {
        after: 900,
        moves: &[
            Move::Begins(UPLOAD, &SENDS_SMALL),
            Move::Ends(UPLOAD),
            Move::Begins(FORM, &IN_THE_LIST),
            Move::Ends(FORM),
        ],
    },
    Cue {
        after: 1_100,
        moves: &[
            Move::HandsIn(1, SHOWN, 61_900),
            Move::Begins(UPLOAD, &TESTS_THE_QUEUE),
        ],
    },
    Cue {
        after: 1_200,
        moves: &[Move::Ends(UPLOAD), Move::HandsIn(2, SENT, 57_400)],
    },
    Cue {
        after: 900,
        moves: &[
            Move::Writes {
                by: MAIN,
                to: VERIFIER,
                line: "The fault is fixed, look again",
                text: "A photo is now made smaller before it is sent. Look at the queue again and run all the tests.",
                wakes: true,
            },
            Move::Begins(VERIFIER, &TESTS_ALL),
        ],
    },
    Cue {
        after: 1_500,
        moves: &[
            Move::Ends(VERIFIER),
            Move::HandsIn(3, NO_FAULT, 39_800),
            Move::Begins(MAIN, &CHECK),
            Move::Turns {
                status: AgentStatus::Working,
                activity: "Running flutter test",
            },
        ],
    },
    Cue {
        after: 1_600,
        moves: &[
            Move::Ends(MAIN),
            Move::Does(
                MAIN,
                &Step::Say(
                    "Receipts are in: take or pick a photo, keep it on the phone, send it when there is a network, see it in the trip. The check found one fault, a photo over 10 MB, and it is fixed.",
                ),
            ),
            Move::Turns {
                status: AgentStatus::ReadyForReview,
                activity: "Ready for review",
            },
        ],
    },
];
