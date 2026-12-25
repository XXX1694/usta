use ade_core::guard::foreign;
use ade_core::strangers::Strangers;
use ade_core::wish::{self, Place, Weight};
use serde_json::Value;

use crate::describe::{is_edit, shell_line, wants};

const ON_THIS_MAC: [&str; 3] = ["://localhost", "://127.0.0.1", "://[::1]"];

pub(crate) fn brought(tool: &str, input: &Value) -> Option<Strangers> {
    foreign::brought(tool, shell_line(input))
}

pub(crate) fn does_more_than_read(tool: &str, input: &Value, place: Place<'_>) -> bool {
    let command = shell_line(input).filter(|_| !tool.starts_with("mcp__"));
    if let Some(command) = command {
        return !wish::only_looks(command, place);
    }
    if is_edit(tool) {
        return wants(tool, input, false, place).weight() > Weight::Usual;
    }
    !foreign::is_quiet(tool) || opens_a_far_page(input)
}

fn opens_a_far_page(input: &Value) -> bool {
    let target = input.get("target").and_then(Value::as_str);
    target.is_some_and(|target| {
        target.contains("://") && !ON_THIS_MAC.iter().any(|near| target.contains(near))
    })
}
