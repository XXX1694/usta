use serde_json::{Map, Value};

use crate::error::DeviceError;
use crate::tree::{Bounds, Node};

const NAMES: [&str; 3] = ["AXLabel", "label", "title"];
const VALUES: [&str; 2] = ["AXValue", "value"];
const ROLE_PREFIX: &str = "AX";

pub fn parse_ui(json: &str) -> Result<Node, DeviceError> {
    let answer: Value = serde_json::from_str(json).map_err(|error| {
        DeviceError::Parse(format!("the accessibility tree is not JSON: {error}"))
    })?;
    let mut seen = 0;
    let children = match &answer {
        Value::Array(elements) => nodes_of(elements, &mut seen),
        Value::Object(element) => vec![node_of(element, &mut seen)],
        _ => {
            return Err(DeviceError::Parse(
                "the accessibility tree is neither a list nor an element".to_owned(),
            ));
        }
    };
    Ok(Node {
        role: "screen".to_owned(),
        children,
        ..Node::default()
    })
}

fn nodes_of(elements: &[Value], seen: &mut usize) -> Vec<Node> {
    elements
        .iter()
        .filter_map(Value::as_object)
        .map(|element| node_of(element, seen))
        .collect()
}

fn node_of(element: &Map<String, Value>, seen: &mut usize) -> Node {
    *seen += 1;
    let reference = format!("e{seen}");
    let disabled = element.get("enabled") == Some(&Value::Bool(false));
    Node {
        reference,
        role: role_of(element),
        name: first_said(element, &NAMES),
        value: first_said(element, &VALUES),
        states: disabled
            .then(|| "disabled".to_owned())
            .into_iter()
            .collect(),
        bounds: element.get("frame").and_then(bounds_of),
        children: element
            .get("children")
            .and_then(Value::as_array)
            .map(|children| nodes_of(children, seen))
            .unwrap_or_default(),
    }
}

fn role_of(element: &Map<String, Value>) -> String {
    let kind = said(element, "type").or_else(|| {
        said(element, "role").map(|role| {
            role.strip_prefix(ROLE_PREFIX)
                .map(str::to_owned)
                .unwrap_or(role)
        })
    });
    let kind = kind.unwrap_or_default().to_ascii_lowercase();
    match kind.as_str() {
        "statictext" => "text".to_owned(),
        "textfield" | "securetextfield" => "textbox".to_owned(),
        "group" | "other" | "" => "group".to_owned(),
        _ => kind,
    }
}

fn first_said(element: &Map<String, Value>, keys: &[&str]) -> String {
    keys.iter()
        .find_map(|key| said(element, key))
        .unwrap_or_default()
}

fn said(element: &Map<String, Value>, key: &str) -> Option<String> {
    match element.get(key)? {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn bounds_of(frame: &Value) -> Option<Bounds> {
    let side = |key: &str| {
        frame
            .get(key)
            .and_then(Value::as_f64)
            .map(|number| number.round() as i32)
    };
    Some(Bounds {
        x: side("x")?,
        y: side("y")?,
        width: side("width")?,
        height: side("height")?,
    })
}
