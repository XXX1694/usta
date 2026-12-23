use serde_json::Value;

const TEXTS: [&str; 26] = [
    "session_id",
    "transcript_path",
    "cwd",
    "scratchpad_dir",
    "permission_mode",
    "model",
    "agent_id",
    "agent_type",
    "prompt_id",
    "source",
    "reason",
    "prompt",
    "tool_name",
    "tool_use_id",
    "message",
    "notification_type",
    "turn_id",
    "message_id",
    "delta",
    "last_assistant_message",
    "task_subject",
    "task_description",
    "trigger",
    "agent_transcript_path",
    "tool_response_text",
    "session_name",
];
const NUMBERS: [&str; 2] = ["index", "duration_ms"];
const SWITCHES: [&str; 3] = ["final", "is_interrupt", "stop_hook_active"];
const LISTS: [&str; 2] = ["permission_suggestions", "background_tasks"];
const GROUPS: [&str; 2] = ["context_window", "effort"];

pub(crate) fn without_odd_fields(mut payload: Value) -> Value {
    if let Some(fields) = payload.as_object_mut() {
        fields.retain(|name, value| is_as_known(name, value));
    }
    payload
}

fn is_as_known(name: &str, value: &Value) -> bool {
    if TEXTS.contains(&name) {
        value.is_string()
    } else if NUMBERS.contains(&name) {
        value.is_u64()
    } else if SWITCHES.contains(&name) {
        value.is_boolean()
    } else if LISTS.contains(&name) {
        value.is_array()
    } else if GROUPS.contains(&name) {
        value.is_object()
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_a_known_field_of_another_type_goes() {
        let mended = without_odd_fields(json!({
            "hook_event_name": "Stop",
            "model": { "id": "claude-opus-5-6" },
            "cwd": "/work",
            "final": "yes",
            "index": -1,
            "tool_input": [1, 2],
            "something_new": null,
        }));
        let wanted = json!({
            "hook_event_name": "Stop",
            "cwd": "/work",
            "tool_input": [1, 2],
            "something_new": null,
        });
        assert_eq!(mended, wanted);
    }
}
