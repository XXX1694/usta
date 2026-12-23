use roxmltree::{Document, Node as Element};

use super::controller::turn_of;
use crate::error::DeviceError;
use crate::live::Turn;
use crate::tree::{Bounds, Node};

const CLOSING: &str = "</hierarchy>";
const OPENINGS: [&str; 2] = ["<?xml", "<hierarchy"];
const FLAGS: [&str; 4] = ["checked", "selected", "focused", "password"];
const PLAIN_VIEWS: [&str; 3] = ["Layout", "View", "ViewGroup"];

pub fn parse_dump(xml: &str) -> Result<Node, DeviceError> {
    let document = Document::parse(xml)
        .map_err(|error| DeviceError::Parse(format!("the UI dump is not XML: {error}")))?;
    let hierarchy = document.root_element();
    if !hierarchy.has_tag_name("hierarchy") {
        return Err(DeviceError::Parse(format!(
            "the UI dump starts with <{}>, not <hierarchy>",
            hierarchy.tag_name().name()
        )));
    }
    let mut seen = 0;
    Ok(Node {
        role: "screen".to_owned(),
        children: children_of(hierarchy, &mut seen),
        ..Node::default()
    })
}

pub(super) fn hierarchy_in(printed: &str) -> Result<&str, DeviceError> {
    let from = OPENINGS.iter().find_map(|opening| printed.find(opening));
    let to = printed
        .rfind(CLOSING)
        .map(|at| at + CLOSING.len())
        .or_else(|| printed.rfind('>').map(|at| at + 1));
    from.zip(to)
        .and_then(|(from, to)| printed.get(from..to))
        .filter(|cut| !cut.is_empty())
        .ok_or_else(|| DeviceError::Failed {
            program: "uiautomator dump".to_owned(),
            detail: last_words(printed),
        })
}

pub(super) fn laid_in(hierarchy: &str) -> Turn {
    Document::parse(hierarchy)
        .ok()
        .and_then(|document| {
            document
                .root_element()
                .attribute("rotation")
                .and_then(|quarters| quarters.parse().ok())
        })
        .map(turn_of)
        .unwrap_or_default()
}

fn last_words(printed: &str) -> String {
    printed
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .unwrap_or("no output")
        .to_owned()
}

fn children_of(parent: Element, seen: &mut usize) -> Vec<Node> {
    parent
        .children()
        .filter(|child| child.has_tag_name("node"))
        .map(|child| node_of(child, seen))
        .collect()
}

fn node_of(element: Element, seen: &mut usize) -> Node {
    *seen += 1;
    let reference = format!("e{seen}");
    let text = said(element, "text");
    let described = said(element, "content-desc");
    let hint = said(element, "hint");
    let class_role = role_of(said(element, "class"));
    let (name, value) = if class_role == "textbox" {
        let typed = if text == hint { "" } else { text };
        (first_said(described, hint), typed)
    } else {
        (first_said(text, described), "")
    };
    let pressable = class_role == "view" && name.is_empty() && is_true(element, "clickable");
    Node {
        secret: is_true(element, "password"),
        id: said(element, "resource-id").to_owned(),
        reference,
        role: if pressable {
            "button".to_owned()
        } else {
            class_role
        },
        name: name.to_owned(),
        value: value.to_owned(),
        states: states_of(element),
        bounds: element.attribute("bounds").and_then(bounds_of),
        children: children_of(element, seen),
    }
}

fn said<'a>(element: Element<'a, '_>, attribute: &str) -> &'a str {
    element.attribute(attribute).unwrap_or_default()
}

fn first_said<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.is_empty() { second } else { first }
}

fn is_true(element: Element, attribute: &str) -> bool {
    element.attribute(attribute) == Some("true")
}

fn role_of(class: &str) -> String {
    let tail = class.rsplit('.').next().unwrap_or(class);
    let role = match tail {
        "Button" | "ImageButton" => "button",
        "EditText" => "textbox",
        "TextView" => "text",
        "ImageView" => "image",
        "CheckBox" => "checkbox",
        "Switch" => "switch",
        "RadioButton" => "radio",
        "" => "view",
        _ if PLAIN_VIEWS.iter().any(|ending| tail.ends_with(ending)) => "view",
        _ => return tail.to_ascii_lowercase(),
    };
    role.to_owned()
}

fn states_of(element: Element) -> Vec<String> {
    let disabled = (element.attribute("enabled") == Some("false")).then_some("disabled");
    FLAGS
        .into_iter()
        .filter(|flag| is_true(element, flag))
        .chain(disabled)
        .map(str::to_owned)
        .collect()
}

fn bounds_of(corners: &str) -> Option<Bounds> {
    let numbers = corners
        .split(['[', ']', ','])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    match numbers.as_slice() {
        [left, top, right, bottom] => Some(Bounds {
            x: *left,
            y: *top,
            width: right.saturating_sub(*left),
            height: bottom.saturating_sub(*top),
        }),
        _ => None,
    }
}
