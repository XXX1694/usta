use std::fs;

use super::clash::Spot;
use super::places::Places;
use super::settings::Settings;

const BASH: &str = "Bash(";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allow {
    pub command: String,
    pub spot: Spot,
}

pub fn allows(places: &Places, settings: &Settings) -> Vec<Allow> {
    let mut denied = Vec::new();
    let mut allowed = Vec::new();
    for layer in &settings.layers {
        let Some(said) = layer.said.get("permissions") else {
            continue;
        };
        let listed = |key: &str| said.get(key).and_then(|said| said.as_array());
        let text = fs::read_to_string(&layer.file).unwrap_or_default();
        let stricter = ["deny", "ask"].into_iter().filter_map(listed).flatten();
        denied.extend(stricter.filter_map(|rule| command_of(rule.as_str()?)));
        for rule in listed("allow").into_iter().flatten() {
            let Some((rule, command)) = rule
                .as_str()
                .and_then(|rule| Some((rule, command_of(rule)?)))
            else {
                continue;
            };
            let line = text.lines().position(|line| line.contains(rule));
            allowed.push(Allow {
                command: command.to_owned(),
                spot: Spot {
                    file: layer.file.clone(),
                    name: places.name_of(&layer.file),
                    line: line.map_or(1, |line| line + 1),
                    text: rule.to_owned(),
                },
            });
        }
    }
    allowed.retain(|allow| !denied.contains(&allow.command.as_str()));
    allowed
}

fn command_of(rule: &str) -> Option<&str> {
    let command = rule.strip_prefix(BASH)?.strip_suffix(')')?;
    let command = command.trim_end_matches(":*").trim_end_matches('*').trim();
    (!command.is_empty() && !command.contains('*')).then_some(command)
}
