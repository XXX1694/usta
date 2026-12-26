use ade_core::{PermissionDecision, QuestionAnswer, Settled};
use ade_words as say;

use crate::closed::Part;
use crate::toasts::Toast;

const ALREADY: &str = "already-answered";

pub(crate) fn decision(
    usual: &'static str,
    decision: PermissionDecision,
    settled: Option<Settled>,
) -> String {
    let settled = settled.filter(|_| Part::Phone.is_open());
    match (settled, decision) {
        (Some(Settled::Sent | Settled::Runs), PermissionDecision::Cancelled) => usual.to_owned(),
        (Some(Settled::Sent), _) => say::phone::allowing().to_owned(),
        (Some(Settled::Runs), _) => say::phone::allowed_and_runs().to_owned(),
        (Some(Settled::AgainstMine), _) => say::phone::ran_all_the_same().to_owned(),
        (Some(Settled::Elsewhere), PermissionDecision::Cancelled) => {
            say::phone::answered_elsewhere().to_owned()
        }
        (Some(Settled::Elsewhere), PermissionDecision::Deny) => {
            say::phone::denied_elsewhere().to_owned()
        }
        (Some(Settled::Elsewhere), _) => say::phone::answered_elsewhere_with(usual),
        (Some(Settled::Here) | None, _) => usual.to_owned(),
    }
}

pub(crate) fn answer(usual: String, answer: QuestionAnswer, settled: Option<Settled>) -> String {
    let is_elsewhere = settled == Some(Settled::Elsewhere) && Part::Phone.is_open();
    match answer {
        QuestionAnswer::Skipped if is_elsewhere => say::phone::answered_elsewhere().to_owned(),
        QuestionAnswer::Skipped | QuestionAnswer::Chosen { .. } => usual,
    }
}

pub(crate) fn already_answered() -> Toast {
    Toast::info(say::phone::already_answered()).key(ALREADY)
}

pub(crate) fn ran_against_the_person(settled: Option<Settled>) -> bool {
    settled == Some(Settled::AgainstMine) && Part::Phone.is_open()
}

pub(crate) fn is_not_proven(settled: Option<Settled>) -> bool {
    matches!(settled, Some(Settled::Sent | Settled::Runs)) && Part::Phone.is_open()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::closed::as_in_a_release;

    #[test]
    fn allowed_is_only_said_of_what_ran() {
        let allow = PermissionDecision::AllowOnce;
        let told = |by, settled| decision("Allowed", by, settled);
        for (by, settled, line) in [
            (allow, None, "Allowed"),
            (allow, Some(Settled::Here), "Allowed"),
            (allow, Some(Settled::Sent), "Allowing…"),
            (allow, Some(Settled::Runs), "Allowed, running"),
            (
                allow,
                Some(Settled::Elsewhere),
                "Answered elsewhere · Allowed",
            ),
            (
                PermissionDecision::Cancelled,
                Some(Settled::Elsewhere),
                "Answered elsewhere",
            ),
            (
                PermissionDecision::Deny,
                Some(Settled::Elsewhere),
                "Denied elsewhere",
            ),
            (
                allow,
                Some(Settled::AgainstMine),
                "You denied it, but it ran: it was allowed elsewhere",
            ),
        ] {
            assert_eq!(told(by, settled), line, "{by:?} {settled:?}");
        }
        as_in_a_release(|| assert_eq!(told(allow, Some(Settled::Sent)), "Allowed"));
    }
}
