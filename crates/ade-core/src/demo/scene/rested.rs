use super::beat::{Beat, Cue, Move, Role, Who};
use super::others::{CURRENCY, WIDGET};
use super::teller::Teller;
use crate::bus::BusEvent;
use crate::demo::harbor_fixes::CURRENCY_PICKER;
use crate::demo::script::Step;
use crate::proof::Proof;
use crate::session::{AgentStatus, GateStatus};
use crate::trace::TraceKind;

const MINUTE: u32 = 60;
pub(super) const LEFT: u32 = 200 * MINUTE;

const RED: Step = Step::Gate {
    check: "tests",
    command: "flutter test test/expenses",
    passed: false,
    verdict: "tests failed (1 of 15)",
    output: "00:03 +14 -1: the picker opens on the last currency\n  Expected: 'KZT'\n    Actual: 'EUR'",
    millis: 2_600,
};

const FIX: Step = Step::Edit {
    path: "lib/expenses/currency_picker.dart",
    added: 4,
    removed: 1,
    diff: "@@ -31,3 +31,6 @@ class CurrencyPicker extends StatefulWidget {\n-  late String code = currencies.first;\n+  late String code =\n+      preferences.lastCurrency(tripId) ??\n+      currencies.first;",
};

const GREEN: Step = Step::Gate {
    check: "tests",
    command: "flutter test test/expenses",
    passed: true,
    verdict: "tests passed (15)",
    output: "00:03 +15: All tests passed!",
    millis: 2_600,
};

pub(super) const READY: Role = Role {
    status: AgentStatus::ReadyForReview,
    activity: Some("Ready for review"),
    ..WIDGET
};

pub(super) const RED_AT_THE_END: Role = Role {
    status: AgentStatus::GateFailed,
    gate: GateStatus::Failed,
    activity: None,
    heard: 48 * MINUTE,
    began: 80 * MINUTE,
    beats: &[
        Beat::Prompt(CURRENCY_PICKER.prompt),
        Beat::Play(&[Step::Say(CURRENCY_PICKER.opening), FIX, RED]),
    ],
    ..CURRENCY
};

pub(super) const SENT: Role = Role {
    status: AgentStatus::ReadyForReview,
    gate: GateStatus::Passed,
    activity: Some("Ready for review"),
    heard: 9 * MINUTE,
    began: 40 * MINUTE,
    beats: &[
        Beat::Prompt(CURRENCY_PICKER.prompt),
        Beat::Play(&[
            Step::Say(CURRENCY_PICKER.opening),
            FIX,
            GREEN,
            Step::Say(CURRENCY_PICKER.closing),
        ]),
    ],
    ..CURRENCY
};

pub(super) const ON_THE_ROAD: Role = Role {
    status: AgentStatus::ReadyForReview,
    gate: GateStatus::Passed,
    activity: Some("Ready for review"),
    heard: 9 * MINUTE,
    began: 40 * MINUTE,
    ..CURRENCY
};

pub(super) const WINNING: Role = Role {
    status: AgentStatus::Working,
    gate: GateStatus::Failed,
    activity: Some("Running flutter test"),
    heard: 4,
    began: 6 * MINUTE,
    turn: 176,
    beats: &[
        Beat::Prompt(CURRENCY_PICKER.prompt),
        Beat::Play(&[Step::Say(CURRENCY_PICKER.opening), RED, FIX]),
    ],
    cues: &[Cue {
        after: 900,
        moves: &[
            Move::Does(Who::Main, &GREEN),
            Move::Does(Who::Main, &Step::Say(CURRENCY_PICKER.closing)),
            Move::Turns {
                status: AgentStatus::ReadyForReview,
                activity: "Ready for review",
            },
        ],
    }],
    ..CURRENCY
};

impl Teller {
    fn is_at_rest(&self) -> bool {
        let status = self.session.agent_status;
        matches!(
            status,
            AgentStatus::ReadyForReview | AgentStatus::GateFailed
        )
    }

    pub(super) fn rested(&mut self) {
        if self.is_at_rest() {
            self.session.rested_at = Some(self.session.updated_at);
        }
    }

    pub(super) fn proves(&mut self) {
        let proof = self.proof().filter(|_| self.is_at_rest());
        self.traces.extend(proof);
    }

    fn proof(&self) -> Option<BusEvent> {
        let told = self.traces.iter().filter_map(|event| match event {
            BusEvent::Trace(trace) => Some(trace),
            _ => None,
        });
        let told: Vec<_> = told.collect();
        let asked = told
            .iter()
            .rposition(|trace| trace.kind == TraceKind::Prompt)?;
        let (asked, since) = (told[asked], &told[asked + 1..]);
        let mut proof = Proof::begins(self.session.id, &asked.summary, asked.started_at);
        since.iter().for_each(|trace| proof.hear(trace));
        proof
            .says_something()
            .then(|| BusEvent::Proof(proof.into()))
    }
}
