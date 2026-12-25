use serde::Deserialize;
use serde_json::{Value, json};

use crate::said::{Call, unless_odd, word};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Choice {
    pub(crate) option_id: String,
    #[serde(default)]
    pub(crate) kind: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Asked {
    pub(crate) session_id: String,
    pub(crate) tool_call: Call,
    #[serde(default, deserialize_with = "unless_odd")]
    options: Option<Vec<Choice>>,
}

const ALLOWS: &str = "allow_once";
const REFUSES: &str = "reject_once";

impl Asked {
    pub(crate) fn choices(&self) -> Vec<Choice> {
        self.options.clone().unwrap_or_default()
    }
}

pub(crate) fn cancelled() -> Value {
    json!({ "outcome": { "outcome": "cancelled" } })
}

pub(crate) fn outcome(choices: &[Choice], decision: Option<&Value>) -> Value {
    let decision = decision.and_then(|decision| decision.pointer("/hookSpecificOutput/decision"));
    let wanted = match decision.and_then(|decision| word(decision, "behavior")) {
        Some("allow") => ALLOWS,
        Some("deny") => REFUSES,
        _ => return cancelled(),
    };
    match choices.iter().find(|choice| choice.kind == wanted) {
        Some(choice) => json!({
            "outcome": { "outcome": "selected", "optionId": choice.option_id },
        }),
        None => cancelled(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_yes_is_for_once_and_a_lasting_yes_is_never_given() {
        let choices: Vec<Choice> = serde_json::from_value(json!([
            { "optionId": "a", "name": "Always", "kind": "allow_always" },
            { "optionId": "b", "name": "Yes", "kind": "allow_once" },
            { "optionId": "c", "name": "No", "kind": "reject_once" },
        ]))
        .unwrap();
        let said = |behavior: &str| {
            let told = json!({ "hookSpecificOutput": { "decision": { "behavior": behavior } } });
            outcome(&choices, Some(&told))["outcome"]["optionId"].clone()
        };
        assert_eq!((said("allow"), said("deny")), (json!("b"), json!("c")));
        assert_eq!(outcome(&choices, None), cancelled());
        assert_eq!(outcome(&choices[..1], None), cancelled());
        let yes = json!({ "hookSpecificOutput": { "decision": { "behavior": "allow" } } });
        assert_eq!(outcome(&choices[..1], Some(&yes)), cancelled());
    }
}
