use serde_json::Value;

use crate::error::DeviceError;
use crate::tree::Bounds;

use super::ui::{IDENTIFIER, NAMES, VALUES, bounds_of, first_said, is_group, said};

const MOST: usize = 40;
pub(super) const QUESTION: &str = "describe-ui";

struct Hollow<'a> {
    element: &'a mut Value,
    identifier: String,
    at: (i32, i32),
}

pub(super) fn look_into(page: &mut Value, ask: impl Fn(&str) -> Result<String, DeviceError>) {
    let hollow = hollow_elements(page);
    if hollow.is_empty() {
        return;
    }
    match ask(&questions(&hollow)) {
        Ok(answers) => fill(hollow, &answers),
        Err(error) => tracing::debug!(%error, "axe could not look into the empty elements"),
    }
}

fn hollow_elements(page: &mut Value) -> Vec<Hollow<'_>> {
    let roots = match page {
        Value::Array(roots) => roots.as_mut_slice(),
        single => std::slice::from_mut(single),
    };
    let Some(screen) = roots.first().and_then(frame) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for root in roots {
        collect(root, screen, &mut found);
    }
    found
}

fn questions(hollow: &[Hollow<'_>]) -> String {
    hollow
        .iter()
        .map(|asked| format!("{QUESTION} --point {},{}\n", asked.at.0, asked.at.1))
        .collect()
}

pub(super) fn answers_in(answers: &str) -> impl Iterator<Item = Value> {
    answers
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|answer| answer["command"] == QUESTION)
        .map(|mut answer| answer["data"]["result"].take())
}

fn fill(hollow: Vec<Hollow<'_>>, answers: &str) {
    for (asked, told) in hollow.into_iter().zip(answers_in(answers)) {
        let same = told
            .as_object()
            .and_then(|told| said(told, IDENTIFIER))
            .is_some_and(|identifier| identifier == asked.identifier);
        if same {
            *asked.element = told;
        }
    }
}

fn collect<'a>(element: &'a mut Value, screen: Bounds, found: &mut Vec<Hollow<'a>>) {
    if let Some((identifier, at)) = left_empty(element, screen) {
        if found.len() < MOST {
            found.push(Hollow {
                element,
                identifier,
                at,
            });
        }
        return;
    }
    let children = element.get_mut("children").and_then(Value::as_array_mut);
    for child in children.into_iter().flatten() {
        collect(child, screen, found);
    }
}

fn left_empty(element: &Value, screen: Bounds) -> Option<(String, (i32, i32))> {
    let fields = element.as_object()?;
    let childless = fields
        .get("children")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty);
    let silent = first_said(fields, &NAMES).is_empty() && first_said(fields, &VALUES).is_empty();
    if !(childless && silent && is_group(fields)) {
        return None;
    }
    let identifier = said(fields, IDENTIFIER)?;
    let bounds = frame(element).filter(|bounds| !bounds.is_empty())?;
    let at = bounds.center();
    let seen = (0..screen.width).contains(&at.0) && (0..screen.height).contains(&at.1);
    seen.then_some((identifier, at))
}

fn frame(element: &Value) -> Option<Bounds> {
    element.get("frame").and_then(bounds_of)
}
