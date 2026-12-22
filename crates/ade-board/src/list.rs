use serde_json::{Map, Value, json};

use crate::aim::Aim;
use crate::reading::read_step;
use crate::scenario::{Act, Step, escaped};

pub const LONGEST_LIST: usize = 25;
const TARGETS: [&str; 9] = [
    "tap", "into", "on", "wait_for", "there", "gone", "enabled", "disabled", "of",
];
const REFERENCE: &str = "ref";

fn is_a_reference(text: &str) -> bool {
    let number = text.strip_prefix('e');
    number.is_some_and(|it| !it.is_empty() && it.bytes().all(|digit| digit.is_ascii_digit()))
}

fn referred(target: &Value) -> Option<&str> {
    match target {
        Value::String(text) if is_a_reference(text.trim()) => Some(text.trim()),
        Value::Object(fields) => fields.get(REFERENCE)?.as_str().map(str::trim),
        _ => None,
    }
}

fn one_step(
    fields: &Map<String, Value>,
    known: &impl Fn(&str) -> Option<Aim>,
) -> Result<Step, String> {
    let mut plain = fields.clone();
    plain.retain(|_, value| !value.is_null());
    let mut pointed = None;
    for name in TARGETS {
        let Some(reference) = plain.get(name).and_then(referred) else {
            continue;
        };
        let aim = known(reference)
            .ok_or_else(|| format!("there is no element {reference} on the last read screen"))?;
        pointed = Some(aim);
        plain.insert(name.to_owned(), json!("pointed at"));
    }
    if let Some(Value::String(text)) = plain.get_mut("type") {
        *text = escaped(text);
    }
    let text = toml::to_string(&json!({ "steps": [plain] })).map_err(|error| error.to_string())?;
    let mut step = read_step(&text)?;
    if let Some(aim) = pointed {
        points_at(&mut step.act, aim);
    }
    Ok(step)
}

fn points_at(act: &mut Act, aim: Aim) {
    match act {
        Act::Tap(of) | Act::WaitFor(of) | Act::Check { of, .. } => *of = aim,
        Act::Type { into: field, .. } | Act::Swipe { on: field, .. } => *field = Some(aim),
        Act::Open(_) | Act::Press(_) | Act::Wait(_) | Act::Note(_) => {}
    }
}

pub fn steps_in(list: &Value, known: impl Fn(&str) -> Option<Aim>) -> Result<Vec<Step>, String> {
    const EXAMPLE: &str = "Give steps as a list, for example [{\"tap\": \"Sign in\"}, {\"type\": \
                           \"Aigerim\", \"into\": \"Name\"}].";
    let list = list
        .as_array()
        .filter(|list| !list.is_empty())
        .ok_or(EXAMPLE)?;
    if list.len() > LONGEST_LIST {
        let given = list.len();
        return Err(format!(
            "A list takes {LONGEST_LIST} steps at most, this one has {given}: send the rest after \
             it."
        ));
    }
    let read = list.iter().enumerate().map(|(at, step)| {
        let fields = step
            .as_object()
            .ok_or_else(|| "a step is an object".to_owned());
        fields
            .and_then(|fields| one_step(fields, &known))
            .map_err(|why| format!("Step {}: {why}", at + 1))
    });
    read.collect()
}
