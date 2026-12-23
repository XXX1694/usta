use std::collections::HashMap;

use serde_json::Value;

use crate::tree::Node;

const HIDDEN: char = '•';
const SKIPPED: [&str; 3] = ["InlineTextBox", "LineBreak", "ListMarker"];
const TRUE_STATES: [&str; 6] = [
    "focused", "selected", "disabled", "required", "readonly", "modal",
];

pub fn convert(nodes: &[Value]) -> Node {
    let known: HashMap<&str, &Value> = nodes
        .iter()
        .filter_map(|node| Some((node["nodeId"].as_str()?, node)))
        .collect();
    let root = nodes
        .iter()
        .find(|node| node.get("parentId").is_none())
        .or_else(|| nodes.first());
    match root.and_then(|root| converted(root, &known)) {
        Some(tree) => tree.compact(),
        None => Node::new("page"),
    }
}

fn converted(raw: &Value, known: &HashMap<&str, &Value>) -> Option<Node> {
    let role = said(&raw["role"]);
    if SKIPPED.contains(&role.as_str()) {
        return None;
    }
    let children = raw["childIds"]
        .as_array()
        .map(|ids| {
            ids.iter()
                .filter_map(|id| known.get(id.as_str()?))
                .filter_map(|child| converted(child, known))
                .collect()
        })
        .unwrap_or_default();
    if raw["ignored"].as_bool() == Some(true) {
        return Some(Node {
            role: "none".to_owned(),
            children,
            ..Node::default()
        });
    }
    let value = said(&raw["value"]);
    Some(Node {
        secret: !value.is_empty() && value.chars().all(|letter| letter == HIDDEN),
        reference: raw["backendDOMNodeId"]
            .as_i64()
            .map(|id| format!("e{id}"))
            .unwrap_or_default(),
        role: plain_role(&role),
        name: said(&raw["name"]).trim().to_owned(),
        value,
        states: states(raw),
        bounds: None,
        id: String::new(),
        children,
    })
}

fn plain_role(role: &str) -> String {
    match role {
        "RootWebArea" => "page".to_owned(),
        "StaticText" => "text".to_owned(),
        "LabelText" | "MenuListPopup" | "Section" | "paragraph" | "generic" | "none" | "" => {
            "generic".to_owned()
        }
        "img" => "image".to_owned(),
        other => other.to_ascii_lowercase(),
    }
}

fn said(field: &Value) -> String {
    match &field["value"] {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn states(raw: &Value) -> Vec<String> {
    let Some(properties) = raw["properties"].as_array() else {
        return Vec::new();
    };
    properties
        .iter()
        .filter_map(|property| {
            let name = property["name"].as_str()?;
            let value = &property["value"]["value"];
            state(name, value)
        })
        .collect()
}

fn state(name: &str, value: &Value) -> Option<String> {
    let yes = value.as_bool() == Some(true) || value.as_str() == Some("true");
    match name {
        "checked" | "pressed" if yes => Some(name.to_owned()),
        "checked" if value.as_str() == Some("mixed") => Some("half checked".to_owned()),
        "expanded" if yes => Some("expanded".to_owned()),
        "expanded" => Some("collapsed".to_owned()),
        "invalid" if yes => Some("invalid".to_owned()),
        "level" => Some(format!("level {}", value.as_i64()?)),
        known if yes && TRUE_STATES.contains(&known) => Some(known.to_owned()),
        _ => None,
    }
}
