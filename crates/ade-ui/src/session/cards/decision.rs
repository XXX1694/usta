use ade_core::{Asked, PermissionDecision, Settled};
use ade_words as say;
use gpui_kit::SharedString;
use gpui_kit::assets::IconName;

use super::face::is_plan;
use super::worded::is_about_edits;
use crate::phone::told;

fn decided(decision: PermissionDecision, tool: &str, asked: Option<&Asked>) -> &'static str {
    let plan = is_plan(tool);
    match decision {
        PermissionDecision::AllowOnce if plan => say::cards::approved(),
        PermissionDecision::AllowAcceptingEdits if plan => say::cards::approved_with_edits(),
        PermissionDecision::Deny if plan => say::cards::kept_planning(),
        PermissionDecision::AllowOnce => say::cards::allowed(),
        PermissionDecision::AllowAlways if asked.is_some_and(is_about_edits) => {
            say::cards::edits_allowed()
        }
        PermissionDecision::AllowAlways => say::cards::always_allowed(),
        PermissionDecision::AllowAcceptingEdits => say::cards::allowed_with_edits(),
        PermissionDecision::AllowInAuto => say::cards::allowed_then_auto(),
        PermissionDecision::Deny => say::cards::denied(),
        PermissionDecision::Cancelled => say::cards::cancelled(),
        PermissionDecision::NotAsked => say::cards::not_asked(),
    }
}

fn icon_of(decision: PermissionDecision, tool: &str) -> IconName {
    match decision {
        PermissionDecision::Deny if is_plan(tool) => IconName::PencilLine,
        PermissionDecision::Deny => IconName::Ban,
        PermissionDecision::Cancelled => IconName::X,
        PermissionDecision::NotAsked => IconName::TriangleAlert,
        _ => IconName::Check,
    }
}

pub(crate) fn told_of(
    decision: PermissionDecision,
    settled: Option<Settled>,
    tool: &str,
    asked: Option<&Asked>,
) -> (IconName, SharedString) {
    let icon = match told::ran_against_the_person(settled) {
        true => IconName::Minus,
        false => icon_of(decision, tool),
    };
    let word = told::decision(decided(decision, tool, asked), decision, settled);
    (icon, word.into())
}

#[cfg(test)]
mod tests {
    use ade_core::deeds::SHELL_TOOL;

    use super::*;

    #[test]
    fn a_plan_that_goes_on_is_not_signed_as_a_refusal() {
        let sign = |tool| told_of(PermissionDecision::Deny, None, tool, None).0;
        assert!(matches!(sign("ExitPlanMode"), IconName::PencilLine));
        assert!(matches!(sign(SHELL_TOOL), IconName::Ban));
    }
}
