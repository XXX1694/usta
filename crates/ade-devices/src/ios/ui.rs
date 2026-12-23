use serde::Deserialize;
use serde_json::{Deserializer, Map, Value};

use crate::error::DeviceError;
use crate::tree::{Bounds, Node};

pub(super) const NAMES: [&str; 3] = ["AXLabel", "label", "title"];
pub(super) const VALUES: [&str; 2] = ["AXValue", "value"];
pub(super) const IDENTIFIER: &str = "AXUniqueId";
const ROLE_PREFIX: &str = "AX";
const SWITCH: &str = "switch";
const DEEPEST: usize = 512;

pub fn parse_ui(json: &str) -> Result<Node, DeviceError> {
    tree_of(&read_page(json)?)
}

pub(super) fn read_page(json: &str) -> Result<Value, DeviceError> {
    let unreadable = |error: serde_json::Error| {
        DeviceError::Parse(format!("the accessibility tree is not JSON: {error}"))
    };
    if depth(json) > DEEPEST {
        return Err(DeviceError::Parse(
            "the accessibility tree is nested too deeply".to_owned(),
        ));
    }
    let mut reader = Deserializer::from_str(json);
    reader.disable_recursion_limit();
    let page = Value::deserialize(&mut reader).map_err(unreadable)?;
    reader.end().map_err(unreadable)?;
    Ok(page)
}

fn depth(json: &str) -> usize {
    let (mut open, mut deepest) = (0_usize, 0);
    let (mut quoted, mut escaped) = (false, false);
    for byte in json.bytes() {
        match byte {
            _ if escaped => escaped = false,
            b'\\' if quoted => escaped = true,
            b'"' => quoted = !quoted,
            b'[' | b'{' if !quoted => {
                open += 1;
                deepest = deepest.max(open);
            }
            b']' | b'}' if !quoted => open = open.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}

pub(super) fn tree_of(page: &Value) -> Result<Node, DeviceError> {
    let mut seen = 0;
    let children = match page {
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
    let role = role_of(element);
    let children = element
        .get("children")
        .and_then(Value::as_array)
        .map(|children| nodes_of(children, seen))
        .unwrap_or_default();
    let knob = (role == SWITCH).then(|| knob_among(&children)).flatten();
    Node {
        secret: is_secret(element),
        id: said(element, IDENTIFIER).unwrap_or_default(),
        reference,
        name: name_of(element, &role, &children),
        role,
        value: first_said(element, &VALUES),
        states: disabled
            .then(|| "disabled".to_owned())
            .into_iter()
            .collect(),
        bounds: knob.or_else(|| element.get("frame").and_then(bounds_of)),
        children,
    }
}

fn is_secret(element: &Map<String, Value>) -> bool {
    ["type", "role", "subrole"]
        .into_iter()
        .filter_map(|key| said(element, key))
        .any(|kind| kind.to_ascii_lowercase().contains("securetextfield"))
}

fn name_of(element: &Map<String, Value>, role: &str, children: &[Node]) -> String {
    let name = first_said(element, &NAMES);
    if name.is_empty() && children.is_empty() && role != "image" {
        return said(element, IDENTIFIER).unwrap_or_default();
    }
    name
}

fn knob_among(children: &[Node]) -> Option<Bounds> {
    children.iter().find_map(|child| {
        child
            .bounds
            .filter(|bounds| child.role == SWITCH && !bounds.is_empty())
            .or_else(|| knob_among(&child.children))
    })
}

pub(super) fn is_group(element: &Map<String, Value>) -> bool {
    role_of(element) == "group"
}

fn role_of(element: &Map<String, Value>) -> String {
    if said(element, "subrole").is_some_and(|subrole| subrole == "AXSwitch") {
        return SWITCH.to_owned();
    }
    let kind = said(element, "type").or_else(|| {
        said(element, "role").map(|role| {
            role.strip_prefix(ROLE_PREFIX)
                .map(str::to_owned)
                .unwrap_or(role)
        })
    });
    let kind = kind.unwrap_or_default().to_ascii_lowercase();
    match kind.as_str() {
        "statictext" | "genericelement" => "text".to_owned(),
        "textfield" | "securetextfield" => "textbox".to_owned(),
        "group" | "other" | "" => "group".to_owned(),
        _ => kind,
    }
}

pub(super) fn first_said(element: &Map<String, Value>, keys: &[&str]) -> String {
    keys.iter()
        .find_map(|key| said(element, key))
        .unwrap_or_default()
}

pub(super) fn said(element: &Map<String, Value>, key: &str) -> Option<String> {
    match element.get(key)? {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

pub(super) fn bounds_of(frame: &Value) -> Option<Bounds> {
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
