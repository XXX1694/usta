use serde_json::Value;

use super::foreign::OURS;
use super::{Guard, Kind};
use crate::deeds;
use crate::wish::Act;

pub const ON_A_PHONE: [&str; 5] = [
    "device_install",
    "device_run",
    "device_app",
    "device_put",
    "device_record",
];

pub fn on_a_phone(tool: &str, input: &Value) -> Option<Guard> {
    let (server, name) = deeds::of_a_server(tool)?;
    let name = name.rsplit("__").next().unwrap_or(name);
    if server != OURS && !tool.contains("usta__") {
        return None;
    }
    let act = match name {
        "device_install" => Act::InstallOnAPhone,
        "device_run" => Act::RunOnAPhone,
        "device_app" => match input.get("do").and_then(Value::as_str) {
            Some("clear_data") => Act::ClearOnAPhone,
            Some("allow" | "forbid") => Act::ChangePermissionOnAPhone,
            _ => Act::RemoveFromAPhone,
        },
        "device_put" => Act::PutFileOnAPhone,
        "device_record" => Act::FilmAPhone,
        _ => return None,
    };
    let kind = Kind::Final;
    Some(Guard { kind, act })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn every_deed_on_a_phone_is_asked_about_and_looking_is_not() {
        let act = |tool: &str, input: Value| on_a_phone(tool, &input).map(|guard| guard.act);
        let named = |name: &str| format!("mcp__usta__{name}");
        for name in ON_A_PHONE {
            assert!(act(&named(name), json!({})).is_some(), "{name}");
        }
        let clears = act(&named("device_app"), json!({ "do": "clear_data" }));
        assert_eq!(clears, Some(Act::ClearOnAPhone));
        let through_another = act("mcp__gemini__mcp__usta__device_run", json!({}));
        assert_eq!(through_another, Some(Act::RunOnAPhone));
        for other in [
            "mcp__usta__device_logs",
            "mcp__usta__device_get",
            "mcp__notes__device_run",
            "Bash",
        ] {
            assert_eq!(act(other, json!({})), None, "{other}");
        }
    }
}
