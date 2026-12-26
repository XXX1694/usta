use super::beat::{Beat, Role};
use super::others::CURRENCY;
use crate::demo::harbor_fixes::CURRENCY_PICKER;
use crate::demo::script::Step;
use crate::session::{AgentStatus, GateStatus};

const MINUTE: u32 = 60;

const RED: Step = Step::Gate {
    check: "tests",
    command: "flutter test",
    passed: false,
    verdict: "tests failed (1 of 48)",
    output: "00:09 +47 -1: a total in yen has no cents\n  Expected: '1200'\n    Actual: '1200.00'",
    millis: 9_400,
};

pub(super) const ROLE: Role = Role {
    key: 41,
    status: AgentStatus::GateFailed,
    gate: GateStatus::Failed,
    activity: None,
    heard: 2 * MINUTE,
    began: 140 * MINUTE,
    beats: &[
        Beat::Prompt(CURRENCY_PICKER.prompt),
        Beat::Play(&[Step::Say(CURRENCY_PICKER.closing)]),
        Beat::Prompt("Put the last three currencies at the top of the list."),
        Beat::Play(&[Step::Say(
            "The last three stand above a thin line, the rest follow as before.",
        )]),
        Beat::Prompt("Sort the rest by name."),
        Beat::Play(&[Step::Say("They are sorted by their full names now.")]),
        Beat::Prompt("Add a search field above the list."),
        Beat::Play(&[Step::Say(
            "The field looks through names and codes, and Escape clears it.",
        )]),
        Beat::Prompt("Keep the list open until a currency is chosen."),
        Beat::Play(&[Step::Say(
            "A tap beside the list no longer closes it, a choice does.",
        )]),
        Beat::Prompt("Use one formatter for all sums."),
        Beat::Play(&[Step::Say(
            "Every sum goes through `formatAmount` now, three copies of it are gone.",
        )]),
        Beat::Prompt("Move the texts into the l10n files."),
        Beat::Play(&[Step::Say(
            "Fourteen texts moved, English and Russian are complete.",
        )]),
        Beat::Prompt("Show the short name of a currency on narrow screens."),
        Beat::Play(&[Step::Say(
            "Below 360 points the code stands instead of the name.",
        )]),
        Beat::Prompt("Tidy the names in the picker."),
        Beat::Play(&[
            Step::Say("The names are the same in the widget and in its tests."),
            RED,
        ]),
    ],
    ..CURRENCY
};
