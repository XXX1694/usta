use std::fmt::Write;

use toml::Value;

use crate::aim::Aim;
use crate::scenario::{Act, Expect, Scenario, Step, VERSION};

pub fn write(scenario: &Scenario) -> String {
    let mut out = format!("version = {VERSION}\nname = {}\n", quoted(&scenario.name));
    if !scenario.about.is_empty() {
        let _ = writeln!(out, "about = {}", quoted(&scenario.about));
    }
    if !scenario.apps.is_empty() {
        out.push_str("\n[apps]\n");
        for (platform, app) in &scenario.apps {
            let _ = writeln!(out, "{} = {}", platform.word(), quoted(app));
        }
    }
    if !scenario.secrets.is_empty() {
        out.push_str("\n[secrets]\n");
        for (name, words) in &scenario.secrets {
            let _ = writeln!(out, "{name} = {}", quoted(words));
        }
    }
    for step in &scenario.steps {
        out.push_str("\n[[steps]]\n");
        for (key, value) in lines(step) {
            let _ = writeln!(out, "{key} = {value}");
        }
    }
    out
}

fn quoted(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

fn number(value: f32) -> String {
    let rounded = (f64::from(value) * 1000.0).round() / 1000.0;
    Value::Float(rounded).to_string()
}

fn lines(step: &Step) -> Vec<(&'static str, String)> {
    let mut lines = match &step.act {
        Act::Open(target) => vec![("open", quoted(target))],
        Act::Tap(aim) => vec![("tap", target(aim))],
        Act::Type { text, into } => {
            let mut lines = vec![("type", quoted(text))];
            lines.extend(into.as_ref().map(|into| ("into", target(into))));
            lines
        }
        Act::Press(key) => vec![("key", quoted(key.name()))],
        Act::Swipe { way, by, on } => {
            let mut lines = vec![("swipe", quoted(way.word())), ("by", number(*by))];
            lines.extend(on.as_ref().map(|on| ("on", target(on))));
            lines
        }
        Act::Wait(time) => vec![("wait", number(time.as_secs_f32()))],
        Act::WaitFor(aim) => vec![("wait_for", target(aim))],
        Act::Note(name) => vec![("note", quoted(name))],
        Act::Check { name, of, expect } => {
            let mut lines = vec![("check", quoted(name))];
            match expect {
                Expect::There => lines.push(("there", target(of))),
                Expect::Gone => lines.push(("gone", target(of))),
                Expect::Enabled => lines.push(("enabled", target(of))),
                Expect::Disabled => lines.push(("disabled", target(of))),
                Expect::Text(text) => {
                    lines.extend([("of", target(of)), ("text", quoted(text))]);
                }
                Expect::Value(value) => {
                    lines.extend([("of", target(of)), ("value", quoted(value))]);
                }
            }
            lines
        }
    };
    let own = step.own.iter();
    lines.extend(own.map(|(platform, aim)| (platform.word(), target(aim))));
    lines
}

fn target(aim: &Aim) -> String {
    let mut parts = Vec::new();
    let mut say = |key: &str, value: Option<String>| {
        parts.extend(value.map(|value| format!("{key} = {value}")));
    };
    say("role", aim.role.as_deref().map(quoted));
    say("name", aim.name.as_deref().map(quoted));
    say("id", aim.id.as_deref().map(quoted));
    say("nth", aim.nth.map(|nth| nth.to_string()));
    let place = |(x, y): (f32, f32)| format!("[{}, {}]", number(x), number(y));
    say("at", aim.at.map(place));
    say("from", aim.from.as_deref().map(quoted));
    format!("{{ {} }}", parts.join(", "))
}
