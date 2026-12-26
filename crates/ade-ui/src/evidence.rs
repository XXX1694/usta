use ade_core::{Evidence, GateStatus, Proof, TaskSession, Tone, WhichChecks};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div};

use crate::fill;
use crate::tokens::size;
use crate::widgets::inline_icon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    Going,
    Passed,
    Failed(usize),
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Judged {
    pub(crate) evidence: Evidence,
    pub(crate) hold: Option<WhichChecks>,
    pub(crate) fell: Option<WhichChecks>,
    fallen: usize,
    the_project_holds: bool,
}

pub(crate) fn parted(told: &str) -> (String, Option<String>) {
    match told.split_once(". ") {
        Some((first, rest)) => (first.to_owned(), Some(rest.to_owned())),
        None => (told.trim_end_matches('.').to_owned(), None),
    }
}

impl Judged {
    pub(crate) fn of(proof: &Proof) -> Option<Self> {
        let checks = proof.checks.iter().chain(&proof.ran);
        Some(Self {
            evidence: proof.evidence()?,
            hold: proof.which_hold(),
            fell: proof.which_fell(),
            fallen: checks.filter(|check| check.tone() == Tone::Failed).count(),
            the_project_holds: proof.checks_of_the_project_hold(),
        })
    }

    pub(crate) fn has_fallen(&self) -> bool {
        self.evidence.tone == Tone::Failed
    }

    pub(crate) fn decides(&self, gate: GateStatus) -> bool {
        let is_open = matches!(self.evidence.tone, Tone::Open | Tone::Unable);
        let the_project_decides = is_open && gate == GateStatus::Passed && self.the_project_holds;
        gate != GateStatus::Running && !the_project_decides
    }

    fn stands(&self) -> Checked {
        match self.evidence.tone {
            Tone::Proven => Checked::Passed,
            Tone::Failed => Checked::Failed(self.fallen.max(1)),
            Tone::Open | Tone::Unable => Checked::Unknown,
        }
    }
}

impl Checked {
    pub(crate) fn of(
        session: &TaskSession,
        judged: Option<&Judged>,
        pass_is_over: bool,
    ) -> Option<Self> {
        let gate = session.gate_status;
        if let Some(judged) = judged.filter(|judged| judged.decides(gate)) {
            return Some(judged.stands());
        }
        match gate {
            GateStatus::Running => Some(Self::Going),
            GateStatus::Failed if session.is_active() => Some(Self::Failed(1)),
            GateStatus::Passed if session.main_agent_works() => None,
            GateStatus::Passed if pass_is_over => Some(Self::Unknown),
            GateStatus::Passed => Some(Self::Passed),
            _ => None,
        }
    }
}

pub(crate) fn sign(tone: Tone, cx: &App) -> Div {
    let theme = cx.theme();
    let (icon, ink) = match tone {
        Tone::Proven => (IconName::Check, theme.success),
        Tone::Open => (IconName::Square, fill::idle(cx)),
        Tone::Unable => (IconName::Minus, fill::idle(cx)),
        Tone::Failed => (IconName::X, theme.danger),
    };
    h_flex()
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(inline_icon(icon).text_color(ink))
}

#[cfg(test)]
pub(crate) mod tests {
    use ade_core::{Ended, ProvenChange, ProvenCheck, SessionId, time};

    use super::*;

    #[test]
    fn the_first_sentence_is_said_and_the_rest_explains_it() {
        let two = parted("Tests passed. Nothing changed since.");
        assert_eq!(two.0, "Tests passed");
        assert_eq!(two.1.as_deref(), Some("Nothing changed since."));
        assert_eq!(parted("Tests passed."), ("Tests passed".to_owned(), None));
    }

    pub(crate) fn proof(path: &str, is_checked: bool, is_edited_since: bool) -> Proof {
        let at = time::now();
        let mut proof = Proof::begins(SessionId::new(), "Add coupons", at);
        proof.changes.push(ProvenChange {
            path: path.to_owned(),
            added: 4,
            removed: 1,
        });
        proof.checks.extend(is_checked.then(|| ProvenCheck {
            name: "tests".to_owned(),
            command: "flutter test".to_owned(),
            passed: true,
            ended: Some(Ended::Passed),
            at,
            started_at: at,
            is_outdated: is_edited_since,
            is_from_earlier: false,
            suites: Vec::new(),
            is_part: false,
        }));
        proof
    }

    fn told(gate: GateStatus, proof: &Proof) -> Option<Checked> {
        let session = TaskSession::new("Coupons", "Add coupons", "/work/shop");
        let session = session.with_gate_status(gate);
        Checked::of(&session, Judged::of(proof).as_ref(), false)
    }

    #[test]
    fn a_pass_is_told_only_while_the_checks_hold() {
        let screen = "lib/cart.dart";
        for (proof, stands, why) in [
            (proof(screen, true, false), Checked::Passed, "nobody saw it"),
            (proof(screen, true, true), Checked::Unknown, "edited"),
            (proof(screen, false, false), Checked::Unknown, "stopped"),
        ] {
            assert_eq!(told(GateStatus::Passed, &proof), Some(stands), "{why}");
        }
    }

    #[test]
    fn what_the_agent_ran_counts_without_the_checks_of_the_project() {
        let gate = GateStatus::NotRun;
        let whole = proof("src/cart.rs", true, false);
        assert_eq!(told(gate, &whole), Some(Checked::Passed));
        let stale = proof("src/cart.rs", true, true);
        assert_eq!(told(gate, &stale), Some(Checked::Unknown));
        assert_eq!(told(GateStatus::Running, &whole), Some(Checked::Going));
    }
}
