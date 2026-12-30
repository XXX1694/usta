use ade_core::ServerCall;
use ade_core::veil::{names_a_secret, speaks_of_a_secret, without_keys};
use ade_words as say;
use serde_json::{Map, Value};

use crate::detail::{DetailLine, clip, plain, quiet, says_something};
use crate::theme::layout::DETAIL_LINES;

const HIDDEN: &str = "•••";
const STEP: &str = "  ";
const DEEPEST: usize = 12;
const NAME_THE_NEIGHBOUR: [&str; 11] = [
    "name",
    "key",
    "element",
    "label",
    "field",
    "variable",
    "selector",
    "target",
    "placeholder",
    "id",
    "type",
];
const ARE_NAMED: [&str; 4] = ["value", "values", "text", "default"];
const LONGEST_LINE: usize = 400;
const MOST_LETTERS: usize = 256 * 1024;

pub fn lines(call: &ServerCall, subagent: Option<&str>, limit: usize) -> Vec<DetailLine> {
    let by = match subagent {
        Some(name) => say::called::by_an_agent(name),
        None => say::called::by_the_main_agent().to_owned(),
    };
    let mut told = vec![quiet(&format!("{} · {by}", call.name()))];
    let mut part = |named: &str, text: String| {
        let text = without_keys(&up_to(&text, MOST_LETTERS));
        let shown = plain(&text).map(|line| in_view(line, limit));
        let shown = clip(shown.collect(), limit);
        if !shown.is_empty() {
            told.push(quiet(named));
            told.extend(shown);
        }
    };
    part(say::called::input(), readable(call.input));
    let named = match call.failed() {
        true => say::called::error(),
        false => say::called::answer(),
    };
    let answer = call.output.filter(|output| says_something(output));
    part(named, answer.map(answered).unwrap_or_default());
    told
}

pub fn is_cut(call: &ServerCall) -> bool {
    let is_long = |text: &str| {
        let mut lines = text.trim_end().lines();
        lines.clone().count() > DETAIL_LINES
            || lines.any(|line| line.chars().count() > LONGEST_LINE)
    };
    is_long(&readable(call.input)) || call.output.is_some_and(|output| is_long(&answered(output)))
}

fn in_view(line: DetailLine, limit: usize) -> DetailLine {
    if limit > DETAIL_LINES || line.text.chars().count() <= LONGEST_LINE {
        return line;
    }
    DetailLine {
        text: format!("{}…", up_to(&line.text, LONGEST_LINE)),
        ..line
    }
}

fn up_to(text: &str, letters: usize) -> String {
    text.chars().take(letters).collect()
}

fn answered(output: &str) -> String {
    let is_told_as_data = output.trim_start().starts_with(['{', '[']);
    let read = is_told_as_data.then(|| serde_json::from_str::<Value>(output));
    match read {
        Some(Ok(value)) => readable(&value),
        _ => output.to_owned(),
    }
}

fn readable(value: &Value) -> String {
    let mut told = Vec::new();
    match value {
        Value::Object(fields) => {
            tell_all(fields, 0, &mut told);
        }
        Value::Array(all) => {
            for (at, value) in all.iter().enumerate() {
                tell(&(at + 1).to_string(), value, 0, &mut told);
            }
        }
        Value::Null => {}
        other => told.push(alone(other)),
    }
    told.join("\n")
}

fn is_one_of(known: &[&str], name: &str) -> bool {
    known.iter().any(|known| name.eq_ignore_ascii_case(known))
}

fn tell_all(fields: &Map<String, Value>, deep: usize, told: &mut Vec<String>) {
    let names_one = |(name, value): (&String, &Value)| {
        is_one_of(&NAME_THE_NEIGHBOUR, name) && value.as_str().is_some_and(speaks_of_a_secret)
    };
    let holds_one = fields.iter().any(names_one);
    for (name, value) in fields {
        match holds_one && !value.is_null() && is_one_of(&ARE_NAMED, name) {
            true => told.push(format!("{}{name}: {HIDDEN}", STEP.repeat(deep))),
            false => tell(name, value, deep, told),
        }
    }
}

fn tell(name: &str, value: &Value, deep: usize, told: &mut Vec<String>) {
    let room = STEP.repeat(deep);
    if names_a_secret(name) && !matches!(value, Value::Null | Value::Bool(_) | Value::Number(_)) {
        return told.push(format!("{room}{name}: {HIDDEN}"));
    }
    let nested = |value: &Value| matches!(value, Value::Object(_) | Value::Array(_));
    match value {
        Value::Object(fields) if !fields.is_empty() && deep < DEEPEST => {
            told.push(format!("{room}{name}:"));
            tell_all(fields, deep + 1, told);
        }
        Value::Array(all) if all.iter().any(nested) && deep < DEEPEST => {
            told.push(format!("{room}{name}:"));
            for (at, value) in all.iter().enumerate() {
                tell(&(at + 1).to_string(), value, deep + 1, told);
            }
        }
        Value::Array(all) if !all.iter().any(nested) => {
            let all: Vec<String> = all.iter().map(alone).collect();
            told.push(format!("{room}{name}: {}", all.join(", ")));
        }
        Value::String(text) if text.contains('\n') => {
            told.push(format!("{room}{name}:"));
            told.extend(text.lines().map(|line| format!("{room}{STEP}{line}")));
        }
        other => told.push(format!("{room}{name}: {}", alone(other))),
    }
}

fn alone(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests;
