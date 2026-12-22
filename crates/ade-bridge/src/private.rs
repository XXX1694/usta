use std::borrow::Cow;

use serde_json::Value;

pub(crate) const OUR_TOOLS: &str = "mcp__usta__";
const TYPES: &str = "device_type";
const TYPED: &str = "text";
const RUNS: &str = "scenario_run";
const VALUES: &str = "values";
const HIDDEN: &str = "••••";
const PASSWORD: &str = "password ••••";

fn private_field(tool: &str) -> Option<&'static str> {
    match tool.strip_prefix(OUR_TOOLS)? {
        TYPES => Some(TYPED),
        RUNS => Some(VALUES),
        _ => None,
    }
}

pub(crate) fn is_private(tool: &str) -> bool {
    private_field(tool).is_some()
}

pub(crate) fn types_into_a_field(tool: &str) -> bool {
    tool.strip_prefix(OUR_TOOLS) == Some(TYPES)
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
    hide(&mut kept[field], instead);
    Cow::Owned(kept)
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
    fn other_tools_and_other_servers_are_left_as_they_are() {
        let input = json!({ "ref": "e3", "text": "words" });
        for tool in ["mcp__usta__device_tap", "mcp__notes__device_type", "Bash"] {
            assert_eq!(*kept(tool, &input), input, "{tool}");
        }
        let empty = json!({ "ref": "e3" });
        assert_eq!(*kept("mcp__usta__device_type", &empty), empty);
    }
}
