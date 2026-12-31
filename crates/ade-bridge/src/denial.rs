use serde_json::{Value, json};

const OUTPUT: &str = "hookSpecificOutput";

pub fn denied(reason: &str) -> Value {
    decided("deny", reason)
}

pub fn asks_first(reason: &str) -> Value {
    decided("ask", reason)
}

fn decided(decision: &str, reason: &str) -> Value {
    json!({
        OUTPUT: {
            "hookEventName": "PreToolUse",
            "permissionDecision": decision,
            "permissionDecisionReason": reason,
        }
    })
}

pub(crate) fn not_allowed(message: &str) -> Value {
    json!({
        OUTPUT: {
            "hookEventName": "PermissionRequest",
            "decision": { "behavior": "deny", "message": message },
        }
    })
}

pub fn reason_of(told: &Value) -> String {
    let reason = &told[OUTPUT]["permissionDecisionReason"];
    reason.as_str().unwrap_or_default().to_owned()
}

pub fn joined(told: Option<Value>, asks: Option<Value>) -> Option<Value> {
    let (mut told, mut asks) = match (told, asks) {
        (Some(told), Some(asks)) => (told, asks),
        (told, asks) => return told.or(asks),
    };
    let more = asks.get_mut(OUTPUT).and_then(Value::as_object_mut);
    match (told.get_mut(OUTPUT).and_then(Value::as_object_mut), more) {
        (Some(output), _) if output.contains_key("permissionDecision") => {}
        (Some(output), Some(more)) => output.append(more),
        _ => return Some(asks),
    }
    Some(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_goes_along_with_what_the_agent_is_told_and_never_softens_a_refusal() {
        let fact = json!({ OUTPUT: { "additionalContext": "The port is 5174" } });
        let both = joined(Some(fact), Some(asks_first("private"))).unwrap();
        assert_eq!(both[OUTPUT]["additionalContext"], "The port is 5174");
        assert_eq!(both[OUTPUT]["permissionDecision"], "ask");
        let refused = joined(Some(denied("no")), Some(asks_first("private")));
        assert_eq!(refused, Some(denied("no")));
        assert_eq!(joined(None, None), None);
        assert_eq!(joined(None, Some(asks_first("x"))), Some(asks_first("x")));
    }
}
