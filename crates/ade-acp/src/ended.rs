use ade_bridge::HookKind;
use serde_json::{Value, json};

use crate::deed::Deed;
use crate::said::{Call, Status, seen, text_of};

fn printed(call: &Call) -> String {
    let parts = call.content.iter().flatten();
    let texts: Vec<String> = parts
        .filter_map(|part| text_of(part.get("content")?))
        .collect();
    if !texts.is_empty() {
        return texts.join("\n");
    }
    match &call.raw_output {
        None => String::new(),
        Some(Value::String(text)) => seen(text),
        Some(other) => {
            let known = ["stdout", "output", "stderr", "text"];
            let known = known.iter().filter_map(|key| other.get(key)?.as_str());
            let known: Vec<String> = known.map(seen).collect();
            match known.is_empty() {
                true => other.to_string(),
                false => known.join("\n"),
            }
        }
    }
}

fn exit_code(call: &Call) -> Option<i64> {
    let output = call.raw_output.as_ref()?;
    let known = ["exitCode", "exit_code"].into_iter();
    known.filter_map(|key| output.get(key)?.as_i64()).next()
}

pub(crate) fn ended(id: &str, call: &Call, deed: Deed) -> HookKind {
    let code = exit_code(call).filter(|code| *code != 0);
    let has_failed = call.status == Some(Status::Failed) || code.is_some();
    if has_failed {
        let said = printed(call);
        let error = match code {
            Some(code) => format!("Exit code {code}\n{said}"),
            None => said,
        };
        return HookKind::PostToolUseFailure {
            tool_name: deed.tool,
            tool_input: deed.input,
            tool_use_id: Some(id.to_owned()),
            error: error.trim_end().into(),
            is_interrupt: false,
        };
    }
    let response = match deed.done {
        Value::Null => json!({ "stdout": printed(call) }),
        done => done,
    };
    HookKind::PostToolUse {
        tool_name: deed.tool,
        tool_input: deed.input,
        tool_use_id: Some(id.to_owned()),
        tool_response: response,
        duration_ms: None,
    }
}
