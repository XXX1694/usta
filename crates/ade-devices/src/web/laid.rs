use std::collections::HashMap;

use serde_json::{Value, json};

use super::VIEWPORT;
use crate::live::Area;
use crate::private::names_a_password;
use crate::sketch::Spot;

pub(super) const QUESTION: &str = "DOMSnapshot.captureSnapshot";
const PRIVATE_KINDS: [&str; 1] = ["password"];
const PRIVATE_FILLS: [&str; 5] = [
    "current-password",
    "new-password",
    "one-time-code",
    "cc-number",
    "cc-csc",
];
const TEST_IDS: [&str; 3] = ["data-testid", "data-test", "data-cy"];
const MOST_CLASSES: usize = 2;

type Rect = [f64; 4];

pub(super) fn asked() -> Value {
    json!({ "computedStyles": [], "includePaintOrder": true })
}

struct Page<'a> {
    strings: &'a [Value],
    document: &'a Value,
}

impl<'a> Page<'a> {
    fn word(&self, at: &Value) -> &'a str {
        let at = at.as_u64().and_then(|at| usize::try_from(at).ok());
        let word = at.and_then(|at| self.strings.get(at));
        word.and_then(Value::as_str).unwrap_or_default()
    }

    fn attributes(&self, node: usize) -> HashMap<&'a str, &'a str> {
        let pairs = self.document["nodes"]["attributes"][node].as_array();
        let (pairs, _) = pairs.map(Vec::as_slice).unwrap_or_default().as_chunks();
        let said = pairs
            .iter()
            .map(|[name, value]| (self.word(name), self.word(value)));
        said.collect()
    }

    fn scrolled(&self) -> (f64, f64) {
        let by = |side: &str| self.document[side].as_f64().unwrap_or_default();
        (by("scrollOffsetX"), by("scrollOffsetY"))
    }

    fn boxes(&self) -> HashMap<usize, (Rect, i64)> {
        let layout = &self.document["layout"];
        let nodes = layout["nodeIndex"].as_array();
        let mut boxes: HashMap<usize, (Rect, i64)> = HashMap::new();
        for (at, node) in nodes.into_iter().flatten().enumerate() {
            let node = node.as_u64().and_then(|node| usize::try_from(node).ok());
            let Some((node, rect)) = node.zip(rect_of(&layout["bounds"][at])) else {
                continue;
            };
            let paint = layout["paintOrders"][at].as_i64().unwrap_or_default();
            let known = boxes.entry(node).or_insert((rect, paint));
            *known = (joined(known.0, rect), known.1.max(paint));
        }
        boxes
    }
}

fn rect_of(bounds: &Value) -> Option<Rect> {
    let sides: Vec<f64> = bounds
        .as_array()?
        .iter()
        .filter_map(Value::as_f64)
        .collect();
    let rect: Rect = sides.try_into().ok()?;
    (rect[2] > 0.0 && rect[3] > 0.0).then_some(rect)
}

fn joined(one: Rect, other: Rect) -> Rect {
    let (left, top) = (one[0].min(other[0]), one[1].min(other[1]));
    let right = (one[0] + one[2]).max(other[0] + other[2]);
    let bottom = (one[1] + one[3]).max(other[1] + other[3]);
    [left, top, right - left, bottom - top]
}

fn selector(tag: &str, attributes: &HashMap<&str, &str>) -> Option<String> {
    let tag = tag.to_lowercase();
    if tag.is_empty() || tag.starts_with(['#', ':']) {
        return None;
    }
    let said = |name: &str| attributes.get(name).filter(|said| !said.trim().is_empty());
    if let Some(id) = said("id") {
        return Some(format!("{tag}#{id}"));
    }
    if let Some((name, id)) = TEST_IDS.iter().find_map(|name| Some((name, said(name)?))) {
        return Some(format!("{tag}[{name}=\"{id}\"]"));
    }
    let classes = said("class").map(|classes| classes.split_whitespace().take(MOST_CLASSES));
    let classes = classes.into_iter().flatten();
    Some(classes.fold(tag, |named, class| format!("{named}.{class}")))
}

fn is_private(attributes: &HashMap<&str, &str>) -> bool {
    let said = |name: &str| attributes.get(name).copied().unwrap_or_default();
    let kind = said("type").to_lowercase();
    let mut fills = said("autocomplete").split_whitespace();
    PRIVATE_KINDS.contains(&kind.as_str())
        || fills.any(|fill| PRIVATE_FILLS.contains(&fill))
        || (attributes.contains_key("value") || !kind.is_empty())
            && [said("name"), said("id")].into_iter().any(names_a_password)
}

pub(super) fn out(seen: &Value) -> HashMap<String, Spot> {
    let strings = seen["strings"].as_array();
    let page = Page {
        strings: strings.map(Vec::as_slice).unwrap_or_default(),
        document: &seen["documents"][0],
    };
    let (across, down) = page.scrolled();
    let nodes = &page.document["nodes"];
    let (wide, tall) = (f64::from(VIEWPORT.0), f64::from(VIEWPORT.1));
    let boxes = page.boxes().into_iter();
    let spots = boxes.filter_map(|(node, (rect, paint))| {
        let reference = format!("e{}", nodes["backendNodeId"][node].as_i64()?);
        let attributes = page.attributes(node);
        let area = Area {
            left: ((rect[0] - across) / wide) as f32,
            top: ((rect[1] - down) / tall) as f32,
            width: (rect[2] / wide) as f32,
            height: (rect[3] / tall) as f32,
        };
        let spot = Spot {
            area,
            paint,
            id: selector(page.word(&nodes["nodeName"][node]), &attributes),
            is_private: is_private(&attributes),
        };
        Some((reference, spot))
    });
    spots.collect()
}
