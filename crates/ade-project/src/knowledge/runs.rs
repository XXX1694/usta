use std::path::PathBuf;

use ade_core::veil::without_keys;
use serde_json::{Map, Value};

use super::places::Places;
use super::plugins::Plugin;
use super::settings::{Settings, State, object_in};
use super::source::{Loads, NotLoaded, Owner, Sort, Source};

const SERVERS: &str = ".mcp.json";
const SERVERS_OF_THE_ORGANIZATION: &str = "managed-mcp.json";
const SERVERS_KEY: &str = "mcpServers";
const HOOKS_KEY: &str = "hooks";
const HOOKS_OF_A_PLUGIN: &str = "hooks/hooks.json";
const EVERYTHING: &str = "*";

type Said = Map<String, Value>;

pub fn servers(
    places: &Places,
    settings: &Settings,
    state: &State,
    plugins: &[Plugin],
) -> Vec<Source> {
    let mut found = Vec::new();
    let managed = places.organization.join(SERVERS_OF_THE_ORGANIZATION);
    add_file(&managed, &Owner::Organization, &mut found);
    for said in state.servers_here().filter_map(Value::as_object) {
        add(said, &Owner::MineHere, Some(&places.state), &mut found);
    }
    let shared = found.len();
    add_file(&places.root.join(SERVERS), &Owner::Project, &mut found);
    for source in &mut found[shared..] {
        source.loads = shared_server(&source.name, settings, state);
    }
    if let Some(said) = state.servers_of_mine().and_then(Value::as_object) {
        add(said, &Owner::Mine, Some(&places.state), &mut found);
    }
    for plugin in plugins {
        let owner = Owner::Plugin(plugin.name.clone());
        add_file(&plugin.folder.join(SERVERS), &owner, &mut found);
        for file in plugin.paths(SERVERS_KEY).unwrap_or_default() {
            add_file(&file, &owner, &mut found);
        }
        for said in plugin.written_out(SERVERS_KEY) {
            add(said, &owner, None, &mut found);
        }
    }
    let off = state.names("disabledMcpServers");
    for source in &mut found {
        if off.contains(&source.name.as_str()) {
            source.loads = Loads::Not(NotLoaded::SwitchedOff);
        }
    }
    found
}

pub fn shared_by_the_project(
    places: &Places,
    settings: &Settings,
    state: &State,
) -> Option<Vec<Source>> {
    let mut found = Vec::new();
    for folder in places.folder.ancestors() {
        let file = folder.join(SERVERS);
        if object_in(&file).is_err() {
            return None;
        }
        add_file(&file, &Owner::Project, &mut found);
    }
    for source in &mut found {
        source.loads = shared_server(&source.name, settings, state);
    }
    Some(found)
}

fn shared_server(name: &str, settings: &Settings, state: &State) -> Loads {
    let is_in = |key: &str| settings.words(key).contains(&name) || state.names(key).contains(&name);
    let is_all = settings.last("enableAllProjectMcpServers") == Some(&Value::Bool(true));
    if is_in("disabledMcpjsonServers") {
        Loads::Not(NotLoaded::SwitchedOff)
    } else if is_all || is_in("enabledMcpjsonServers") {
        Loads::AtStart
    } else {
        Loads::Not(NotLoaded::WaitsForApproval)
    }
}

fn add_file(file: &PathBuf, owner: &Owner, found: &mut Vec<Source>) {
    let Ok(Some(whole)) = object_in(file) else {
        return;
    };
    let inside = whole.get(SERVERS_KEY).and_then(Value::as_object);
    let said = match owner {
        Owner::Plugin(_) => inside.unwrap_or(&whole),
        _ => match inside {
            Some(said) => said,
            None => return,
        },
    };
    add(said, owner, Some(file), found);
}

fn add(said: &Said, owner: &Owner, file: Option<&PathBuf>, found: &mut Vec<Source>) {
    for (name, server) in said {
        if found.iter().any(|known| known.name == *name) {
            continue;
        }
        found.push(Source {
            about: kind_of(server).to_owned(),
            file: file.cloned(),
            ..Source::new(Sort::Server, owner.clone(), name, Loads::AtStart)
        });
    }
}

fn kind_of(server: &Value) -> &str {
    let named = server.get("type").and_then(Value::as_str);
    named.unwrap_or(match server.get("url") {
        Some(_) => "http",
        None => "stdio",
    })
}

pub fn hooks(settings: &Settings, plugins: &[Plugin], own_mark: &str) -> Vec<Source> {
    let mut found = Vec::new();
    let is_all_off = settings.last("disableAllHooks") == Some(&Value::Bool(true));
    for layer in &settings.layers {
        let said = layer.said.get(HOOKS_KEY).and_then(Value::as_object);
        if let Some(said) = said {
            add_hooks(said, &layer.owner, Some(&layer.file), own_mark, &mut found);
        }
    }
    for plugin in plugins {
        let owner = Owner::Plugin(plugin.name.clone());
        let more = plugin.paths(HOOKS_KEY).unwrap_or_default();
        for file in std::iter::once(plugin.folder.join(HOOKS_OF_A_PLUGIN)).chain(more) {
            let whole = object_in(&file).ok().flatten().unwrap_or_default();
            if let Some(said) = whole.get(HOOKS_KEY).and_then(Value::as_object) {
                add_hooks(said, &owner, Some(&file), own_mark, &mut found);
            }
        }
        for said in plugin.written_out(HOOKS_KEY) {
            add_hooks(said, &owner, None, own_mark, &mut found);
        }
    }
    if is_all_off {
        for source in &mut found {
            source.loads = Loads::Not(NotLoaded::SwitchedOff);
        }
    }
    found
}

fn add_hooks(
    said: &Said,
    owner: &Owner,
    file: Option<&PathBuf>,
    own_mark: &str,
    found: &mut Vec<Source>,
) {
    for (event, groups) in said {
        for group in groups.as_array().into_iter().flatten() {
            let matcher = group.get("matcher").and_then(Value::as_str);
            let name = match matcher.filter(|said| !said.is_empty() && *said != EVERYTHING) {
                Some(matcher) => format!("{event} · {matcher}"),
                None => event.clone(),
            };
            let runs = group.get(HOOKS_KEY).and_then(Value::as_array);
            for hook in runs.into_iter().flatten() {
                let command = what_runs(hook);
                let is_ours = !own_mark.is_empty() && command.contains(own_mark);
                let owner = if is_ours { &Owner::Usta } else { owner };
                found.push(Source {
                    about: without_keys(command),
                    file: file.cloned(),
                    ..Source::new(Sort::Hook, owner.clone(), &name, Loads::Runs)
                });
            }
        }
    }
}

fn what_runs(hook: &Value) -> &str {
    ["command", "prompt", "url", "type"]
        .iter()
        .find_map(|key| hook.get(key)?.as_str())
        .unwrap_or_default()
}
