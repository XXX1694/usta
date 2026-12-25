use serde_json::{Map, Value, json};

const TOLD: &str = "hookSpecificOutput";

fn decided(decision: &str, reason: &str) -> Value {
    json!({
        TOLD: {
            "hookEventName": "PreToolUse",
            "permissionDecision": decision,
            "permissionDecisionReason": reason,
        }
    })
}

pub fn denied(reason: &str) -> Value {
    decided("deny", reason)
}

pub fn asked(reason: &str) -> Value {
    decided("ask", reason)
}

pub fn reason_of(told: &Value) -> String {
    let reason = &told[TOLD]["permissionDecisionReason"];
    reason.as_str().unwrap_or_default().to_owned()
}

pub fn both(told: Option<Value>, asked: Option<Value>) -> Option<Value> {
    let (Some(mut told), Some(asked)) = (told.clone(), asked.clone()) else {
        return told.or(asked);
    };
    let own = |value: &Value| value.get(TOLD).and_then(Value::as_object).cloned();
    let mut all: Map<String, Value> = own(&told).unwrap_or_default();
    all.extend(own(&asked).unwrap_or_default());
    told[TOLD] = Value::Object(all);
    Some(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_joins_what_is_told_to_the_agent() {
        let fact = json!({ TOLD: { "hookEventName": "PreToolUse", "additionalContext": "a" } });
        let question = asked("Wants to merge a pull request");
        let whole = both(Some(fact.clone()), Some(question.clone())).unwrap();
        assert_eq!(whole[TOLD]["additionalContext"], "a");
        assert_eq!(whole[TOLD]["permissionDecision"], "ask");
        assert_eq!(both(Some(fact.clone()), None), Some(fact));
        assert_eq!(both(None, Some(question.clone())), Some(question));
        assert_eq!(both(None, None), None);
    }
}
