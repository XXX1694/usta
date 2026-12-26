use ade_core::PermissionDecision;
use serde_json::{Value, json};

pub const DENIED: &str = "Denied in Usta";

fn into_mode(mode: &str) -> Value {
    json!({ "type": "setMode", "mode": mode, "destination": "session" })
}

pub(super) fn accepting_edits() -> Value {
    into_mode("acceptEdits")
}

pub(super) fn permission_answer(
    decision: PermissionDecision,
    reason: Option<&str>,
    suggestions: &[Value],
    plan: Option<Value>,
) -> Option<Value> {
    let mut decision = match decision {
        PermissionDecision::AllowOnce => json!({ "behavior": "allow" }),
        PermissionDecision::AllowAlways if suggestions.is_empty() => json!({ "behavior": "allow" }),
        PermissionDecision::AllowAlways => {
            json!({ "behavior": "allow", "updatedPermissions": suggestions })
        }
        PermissionDecision::AllowAcceptingEdits => json!({
            "behavior": "allow",
            "updatedPermissions": [accepting_edits()],
        }),
        PermissionDecision::AllowInAuto => json!({
            "behavior": "allow",
            "updatedPermissions": [into_mode("auto")],
        }),
        PermissionDecision::Deny => {
            let message = reason
                .map(str::trim)
                .filter(|reason| !reason.is_empty())
                .unwrap_or(DENIED);
            json!({ "behavior": "deny", "message": message })
        }
        PermissionDecision::Cancelled | PermissionDecision::NotAsked => return None,
    };
    if let Some(plan) = plan.filter(|_| decision["behavior"] == "allow") {
        decision["updatedInput"] = plan;
    }
    Some(decided_as(&decision))
}

pub(super) fn decided_as(decision: &Value) -> Value {
    json!({
        "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_to_auto_is_what_claude_code_takes_byte_for_byte() {
        let answer = permission_answer(PermissionDecision::AllowInAuto, None, &[], None);
        assert_eq!(
            answer.map(|answer| answer["hookSpecificOutput"]["decision"].to_string()),
            Some(
                concat!(
                    r#"{"behavior":"allow","updatedPermissions":"#,
                    r#"[{"type":"setMode","mode":"auto","destination":"session"}]}"#
                )
                .to_owned()
            )
        );
    }
}
