use std::borrow::Cow;

use ade_core::guard::ON_A_PHONE;
use serde_json::Value;

pub(crate) const OUR_TOOLS: &str = "mcp__usta__";
const TYPES: &str = "device_type";
const TYPED: &str = "text";
const PLAYS: &str = "device_steps";
const STEPS: &str = "steps";
const TYPED_IN_A_STEP: &str = "type";
const RUNS: &str = "scenario_run";
const VALUES: &str = "values";
const HIDDEN: &str = "••••";
const PASSWORD: &str = "password ••••";

fn private_field(tool: &str) -> Option<&'static str> {
    match tool.strip_prefix(OUR_TOOLS)? {
        TYPES => Some(TYPED),
        PLAYS => Some(STEPS),
        RUNS => Some(VALUES),
        _ => None,
    }
}

pub(crate) fn is_private(tool: &str) -> bool {
    private_field(tool).is_some()
}

pub(crate) fn needs_its_plan_told(tool: &str) -> Option<&str> {
    tool.strip_prefix(OUR_TOOLS)
        .filter(|tool| *tool == RUNS || ON_A_PHONE.contains(tool))
}

pub(crate) fn types_into_a_field(tool: &str) -> bool {
    matches!(tool.strip_prefix(OUR_TOOLS), Some(TYPES | PLAYS))
}

pub(crate) fn kept<'a>(tool: &str, input: &'a Value) -> Cow<'a, Value> {
    with(tool, input, HIDDEN)
}

pub(crate) fn as_a_password<'a>(tool: &str, input: &'a Value) -> Cow<'a, Value> {
    with(tool, input, PASSWORD)
}

fn with<'a>(tool: &str, input: &'a Value, instead: &str) -> Cow<'a, Value> {
    let Some(field) = private_field(tool).filter(|field| input.get(field).is_some()) else {
        return Cow::Borrowed(input);
    };
    let mut kept = input.clone();
    if field == STEPS {
        hide_in_steps(&mut kept[STEPS], instead);
    } else {
        hide(&mut kept[field], instead);
    }
    Cow::Owned(kept)
}

fn hide_in_steps(steps: &mut Value, instead: &str) {
    let Value::Array(steps) = steps else {
        return hide(steps, instead);
    };
    for step in steps {
        if !step.is_object() {
            hide(step, instead);
        } else if let Some(typed) = step.get_mut(TYPED_IN_A_STEP) {
            hide(typed, instead);
        }
    }
}

fn hide(value: &mut Value, instead: &str) {
    match value {
        Value::Object(fields) => fields.values_mut().for_each(|value| hide(value, instead)),
        Value::Array(values) => values.iter_mut().for_each(|value| hide(value, instead)),
        Value::Null => {}
        other => *other = Value::from(instead),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_what_is_typed_is_hidden() {
        let typing = json!({ "ref": "e3", "text": "hunter2", "device": "web" });
        assert_eq!(
            *kept("mcp__usta__device_type", &typing),
            json!({ "ref": "e3", "text": HIDDEN, "device": "web" })
        );
        let running = json!({ "name": "sign-in", "values": { "pin": 1234, "a": [true, null] } });
        assert_eq!(
            *kept("mcp__usta__scenario_run", &running),
            json!({ "name": "sign-in", "values": { "pin": HIDDEN, "a": [HIDDEN, null] } })
        );
    }

    #[test]
    fn what_a_list_of_steps_types_is_hidden_and_the_rest_of_it_stays() {
        let list = json!({ "steps": [
            { "tap": "Sign in" },
            { "type": "hunter2", "into": { "name": "Password" } },
        ] });
        assert_eq!(
            *kept("mcp__usta__device_steps", &list),
            json!({ "steps": [
                { "tap": "Sign in" },
                { "type": HIDDEN, "into": { "name": "Password" } },
            ] })
        );
        assert!(types_into_a_field("mcp__usta__device_steps"));
    }

    #[test]
    fn a_list_of_steps_that_is_no_list_is_hidden_as_a_whole() {
        let hidden = |steps: Value| {
            let broken = json!({ "steps": steps, "device": "web" });
            kept("mcp__usta__device_steps", &broken)["steps"].clone()
        };
        assert_eq!(hidden(json!("[{\"type\": \"hunter2\"}]")), HIDDEN);
        assert_eq!(
            hidden(json!({ "type": "hunter2", "into": "Password" })),
            json!({ "type": HIDDEN, "into": HIDDEN })
        );
        assert_eq!(
            hidden(json!(["type hunter2", { "tap": "Sign in" }])),
            json!([HIDDEN, { "tap": "Sign in" }])
        );
    }

    #[test]
    fn other_tools_and_other_servers_are_left_as_they_are() {
        let input = json!({ "ref": "e3", "text": "words" });
        for tool in ["mcp__usta__device_tap", "mcp__notes__device_type", "Bash"] {
            assert_eq!(*kept(tool, &input), input, "{tool}");
        }
        let empty = json!({ "ref": "e3" });
        assert_eq!(*kept("mcp__usta__device_type", &empty), empty);
    }
}
