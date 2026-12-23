use super::beat::Request;
use crate::asked::AskedKind;
use crate::demo::script::Step;

pub(super) const fn read(target: &'static str) -> Step {
    Step::Tool {
        tool: "Read",
        target,
        output: "",
        millis: 700,
        tokens: 1_200,
    }
}

pub(super) const fn search(target: &'static str) -> Step {
    Step::Tool {
        tool: "Grep",
        target,
        output: "",
        millis: 500,
        tokens: 300,
    }
}

pub(super) const fn runs(command: &'static str, output: &'static str) -> Step {
    Step::Shell {
        command,
        output,
        exit_code: 0,
        millis: 5_000,
    }
}

pub(super) const STORE: Step = Step::Edit {
    path: "lib/receipts/receipt_store.dart",
    added: 23,
    removed: 0,
    diff: include_str!("text/receipt_store.diff"),
};
pub(super) const RECEIPT_IN_EXPENSE: Step = Step::Edit {
    path: "lib/expenses/expense.dart",
    added: 2,
    removed: 0,
    diff: include_str!("text/receipt_state.diff"),
};
pub(super) const COPY_IN_EXPENSE: Step = Step::Edit {
    path: "lib/expenses/expense.dart",
    added: 2,
    removed: 0,
    diff: include_str!("text/receipt_copy.diff"),
};
pub(super) const FIELD: Step = Step::Edit {
    path: "lib/expenses/expense_form.dart",
    added: 7,
    removed: 1,
    diff: include_str!("text/receipt_form.diff"),
};
pub(super) const SENDS: Step = Step::Edit {
    path: "lib/sync/receipt_upload.dart",
    added: 16,
    removed: 0,
    diff: include_str!("text/receipt_upload.diff"),
};
pub(super) const SENDS_SMALL: Step = Step::Edit {
    path: "lib/sync/receipt_upload.dart",
    added: 5,
    removed: 1,
    diff: include_str!("text/receipt_limit.diff"),
};
pub(super) const IN_THE_LIST: Step = Step::Edit {
    path: "lib/trips/expense_row.dart",
    added: 3,
    removed: 0,
    diff: include_str!("text/receipt_row.diff"),
};

pub(super) const TESTS_THE_STORE: Step =
    runs("flutter test test/receipts", "00:03 +7: All tests passed!");
pub(super) const TESTS_THE_FORM: Step =
    runs("flutter test test/expenses", "00:06 +18: All tests passed!");
pub(super) const TESTS_THE_QUEUE: Step =
    runs("flutter test test/sync", "00:04 +9: All tests passed!");
pub(super) const TESTS_ALL: Step = runs("flutter test", "00:12 +51: All tests passed!");
pub(super) const BIG_PHOTO: Step = Step::Shell {
    command: "flutter test test/sync/big_photo_test.dart",
    output: "00:03 +0 -1: a photo of 14 MB leaves the queue [E]",
    exit_code: 1,
    millis: 5_000,
};
pub(super) const CHECK: Step = Step::Gate {
    check: "tests",
    command: "flutter test",
    passed: true,
    verdict: "tests passed (51)",
    output: "00:12 +51: All tests passed!",
    millis: 12_000,
};

pub(super) const CROPPER: Request = Request {
    tool: "Bash",
    detail: "flutter pub add image_cropper",
    kind: AskedKind::Command,
    path: None,
    text: "flutter pub add image_cropper",
    always: "allows commands that start with \"flutter pub add\" without asking in this project",
};
pub(super) const ASKS_FOR_THE_CROPPER: &str = "Allow Bash: flutter pub add image_cropper";

pub(super) const STORED: &str = "Receipts stay on the phone. `ReceiptStore` keeps one photo for each expense and forgets it with the expense. Seven tests cover it.";
pub(super) const SHOWN: &str = "The form takes a photo or picks one, crops it, and shows it in the list of the trip. Saving works without a network.";
pub(super) const SENT: &str = "Receipts go out with the queue. A photo is made smaller than 10 MB first, and one that cannot be sent says why.";
pub(super) const FAULT: &str = "One fault: a photo over 10 MB never leaves the queue, the server refuses it and the queue tries for ever. The two changes in `expense.dart` fit together.";
pub(super) const NO_FAULT: &str = "Fixed: a photo of 14 MB now leaves the queue in 3 s. Nothing else is broken, all 51 tests pass.";
