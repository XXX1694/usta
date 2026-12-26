use serde_json::{Value, json};

use crate::said::word;

pub fn servers_in(config: &str) -> Vec<Value> {
    let config: Value = serde_json::from_str(config).unwrap_or_default();
    let known = config.get("mcpServers").and_then(Value::as_object);
    let known = known.into_iter().flatten();
    known
        .filter_map(|(name, server)| {
            let command = word(server, "command")?;
            let args = server.get("args").cloned();
            let env = server.get("env").and_then(Value::as_object);
            let env = env.into_iter().flatten();
            let env: Vec<Value> = env
                .map(|(name, value)| json!({ "name": name, "value": value }))
                .collect();
            Some(json!({
                "name": name,
                "command": command,
                "args": args.unwrap_or_else(|| json!([])),
                "env": env,
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tools_of_usta_are_named_as_the_protocol_names_them() {
        let config = r#"{"mcpServers":{"usta":{"command":"/a/usta","args":["mcp"],
            "env":{"USTA_SESSION":"s"}}}}"#;
        assert_eq!(
            servers_in(config),
            [json!({
                "name": "usta",
                "command": "/a/usta",
                "args": ["mcp"],
                "env": [{ "name": "USTA_SESSION", "value": "s" }],
            })]
        );
        assert_eq!(servers_in("not json"), Vec::<Value>::new());
        assert_eq!(servers_in("{}"), Vec::<Value>::new());
    }
}
