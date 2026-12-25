use ade_core::guard::foreign;
use ade_core::strangers::Strangers;
use ade_core::wish::{self, Place, Weight};
use serde_json::Value;

use crate::describe::{is_edit, shell_line, wants};

const ON_THIS_MAC: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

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
    let address = target.and_then(|target| target.split_once("://"));
    address.is_some_and(|(_, rest)| {
        let host = rest.split(['/', '?', '#', '\\']).next().unwrap_or(rest);
        let is_near = |near: &&str| {
            let port = host.strip_prefix(*near);
            port.is_some_and(|port| port.is_empty() || port.starts_with(':'))
        };
        host.contains('@') || !ON_THIS_MAC.iter().any(is_near)
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_page_of_this_mac_is_told_from_a_far_one() {
        for (target, is_far) in [
            ("http://localhost:3000/a", false),
            ("http://127.0.0.1", false),
            ("http://[::1]:80/", false),
            ("com.example.harbor", false),
            ("https://a.example/?at=://localhost", true),
            ("http://localhost.a.example", true),
            ("http://localhost:80@a.example/", true),
        ] {
            let input = json!({ "target": target });
            assert_eq!(opens_a_far_page(&input), is_far, "{target}");
        }
    }
}
