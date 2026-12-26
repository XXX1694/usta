use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::page::{Opened, Page, markdown_in, open};
use super::places::Places;
use super::plugins::Plugin;
use super::settings::Settings;
use super::source::{Loads, NotLoaded, Owner, Sort, Source};
use super::weight::tokens;
use crate::frontmatter::{split, value_in};

const SKILL: &str = "SKILL.md";
const LONGEST: usize = 1_536;
const DEEPEST_FOLDER: usize = 4;

struct Listed {
    owner: Owner,
    name: String,
    file: PathBuf,
}

pub fn skills(places: &Places, settings: &Settings, plugins: &[Plugin]) -> Vec<Source> {
    let mut listed = Vec::new();
    let organization = places.organization.join(".claude");
    for (owner, home) in [
        (Owner::Organization, organization.as_path()),
        (Owner::Mine, places.config.as_path()),
    ] {
        skills_in(&home.join("skills"), &owner, &mut listed);
        commands_in(&home.join("commands"), &owner, &mut listed);
    }
    for folder in shared_folders(places, "skills") {
        skills_in(&folder, &Owner::Project, &mut listed);
    }
    for folder in shared_folders(places, "commands") {
        commands_in(&folder, &Owner::Project, &mut listed);
    }
    for plugin in plugins {
        of_a_plugin(plugin, &mut listed);
    }
    let longest = settings
        .last("skillListingMaxDescChars")
        .and_then(Value::as_u64)
        .and_then(|most| usize::try_from(most).ok())
        .unwrap_or(LONGEST);
    let overrides = settings.pairs("skillOverrides");
    let mut names = HashSet::new();
    let read = |one: Listed| {
        let is_first = names.insert(one.name.clone());
        let chosen = match one.owner {
            Owner::Plugin(_) => None,
            _ => overrides
                .get(one.name.as_str())
                .and_then(|value| value.as_str()),
        };
        skill(one, is_first, chosen, longest)
    };
    listed.into_iter().filter_map(read).collect()
}

fn skill(one: Listed, is_first: bool, chosen: Option<&str>, longest: usize) -> Option<Source> {
    let page = match open(&one.file) {
        Opened::Page(page) => page,
        Opened::Not(why) => return Some(refused(Sort::Skill, one, why)),
        Opened::Gone => return None,
    };
    let head = split(&page.text).map_or("", |(head, _)| head);
    let about = value_in(head, "description").unwrap_or_default();
    let when = value_in(head, "when_to_use").unwrap_or_default();
    let said: String = format!("{about} {when}")
        .trim()
        .chars()
        .take(longest)
        .collect();
    let paths = page.paths();
    let by_hand = value_in(head, "disable-model-invocation").is_some_and(|said| said == "true");
    let loads = match chosen {
        _ if !is_first => Loads::Not(NotLoaded::Overshadowed),
        Some("off") => Loads::Not(NotLoaded::SwitchedOff),
        Some("user-invocable-only") => Loads::Not(NotLoaded::ByHandOnly),
        _ if by_hand => Loads::Not(NotLoaded::ByHandOnly),
        _ if !paths.is_empty() => Loads::OnTouch(paths),
        _ => Loads::AtStart,
    };
    let weighed = match chosen {
        Some("name-only") => one.name.clone(),
        _ => format!("{}: {said}", one.name),
    };
    Some(entry(Sort::Skill, one, &page, loads, about, &weighed))
}

pub fn agents(places: &Places, plugins: &[Plugin]) -> Vec<Source> {
    let mut listed = Vec::new();
    let mut add = |file: PathBuf, owner: Owner, before: &str| {
        let name = file.file_stem().map(|name| name.to_string_lossy());
        listed.push(Listed {
            owner,
            name: format!("{before}{}", name.unwrap_or_default()),
            file,
        });
    };
    let organization = places.organization.join(".claude/agents");
    for file in markdown_in(&organization, DEEPEST_FOLDER) {
        add(file, Owner::Organization, "");
    }
    for folder in shared_folders(places, "agents") {
        for file in markdown_in(&folder, DEEPEST_FOLDER) {
            add(file, Owner::Project, "");
        }
    }
    for file in markdown_in(&places.config.join("agents"), DEEPEST_FOLDER) {
        add(file, Owner::Mine, "");
    }
    for plugin in plugins {
        let files = plugin
            .paths("agents")
            .unwrap_or_else(|| markdown_in(&plugin.folder.join("agents"), DEEPEST_FOLDER));
        for file in files {
            add(
                file,
                Owner::Plugin(plugin.name.clone()),
                &format!("{}:", plugin.name),
            );
        }
    }
    let mut names = HashSet::new();
    let read = |mut one: Listed| {
        let page = match open(&one.file) {
            Opened::Page(page) => page,
            Opened::Not(why) => return Some(refused(Sort::Agent, one, why)),
            Opened::Gone => return None,
        };
        let (head, _) = split(&page.text)?;
        let about = value_in(head, "description")?;
        if let (Some(name), false) = (value_in(head, "name"), one.name.contains(':')) {
            one.name = name;
        }
        let loads = match names.insert(one.name.clone()) {
            true => Loads::AtStart,
            false => Loads::Not(NotLoaded::Overshadowed),
        };
        let weighed = format!("{}: {about}", one.name);
        Some(entry(Sort::Agent, one, &page, loads, about, &weighed))
    };
    listed.into_iter().filter_map(read).collect()
}

fn entry(
    sort: Sort,
    one: Listed,
    page: &Page,
    loads: Loads,
    about: String,
    weighed: &str,
) -> Source {
    Source {
        about,
        tokens: Some(tokens(weighed)),
        ..page.source(sort, one.owner, one.name, loads)
    }
}

fn refused(sort: Sort, one: Listed, why: NotLoaded) -> Source {
    Source {
        file: Some(one.file),
        ..Source::new(sort, one.owner, one.name, Loads::Not(why))
    }
}

fn shared_folders(places: &Places, name: &str) -> Vec<PathBuf> {
    let inside = |folder: &Path| folder.join(".claude").join(name);
    let mut folders: Vec<PathBuf> = places
        .up_to_the_root()
        .iter()
        .map(|folder| inside(folder))
        .filter(|folder| *folder != places.config.join(name))
        .collect();
    if places.main != places.root && !inside(&places.root).is_dir() {
        folders.push(inside(&places.main));
    }
    folders
}

fn skills_in(folder: &Path, owner: &Owner, listed: &mut Vec<Listed>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut folders: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    folders.sort_unstable();
    for folder in folders {
        let file = folder.join(SKILL);
        if let (true, Some(name)) = (file.is_file(), folder.file_name()) {
            listed.push(Listed {
                owner: owner.clone(),
                name: named(owner, &name.to_string_lossy()),
                file,
            });
        }
    }
}

fn commands_in(folder: &Path, owner: &Owner, listed: &mut Vec<Listed>) {
    for file in markdown_in(folder, DEEPEST_FOLDER) {
        command(file, owner, listed);
    }
}

fn command(file: PathBuf, owner: &Owner, listed: &mut Vec<Listed>) {
    if let Some(name) = file.file_stem() {
        listed.push(Listed {
            owner: owner.clone(),
            name: named(owner, &name.to_string_lossy()),
            file,
        });
    }
}

fn named(owner: &Owner, name: &str) -> String {
    match owner {
        Owner::Plugin(plugin) => format!("{plugin}:{name}"),
        _ => name.to_owned(),
    }
}

fn of_a_plugin(plugin: &Plugin, listed: &mut Vec<Listed>) {
    let owner = Owner::Plugin(plugin.name.clone());
    skills_in(&plugin.folder.join("skills"), &owner, listed);
    let more = plugin.paths("skills").unwrap_or_default();
    let is_told_as_mine = listed
        .iter()
        .any(|one| one.file == plugin.folder.join(SKILL));
    let is_one_skill =
        !is_told_as_mine && !plugin.folder.join("skills").is_dir() && more.is_empty();
    let alone = is_one_skill.then(|| plugin.folder.clone());
    for folder in more.into_iter().chain(alone) {
        let file = folder.join(SKILL);
        if file.is_file() {
            let name = folder.file_name().map(|name| name.to_string_lossy());
            listed.push(Listed {
                owner: owner.clone(),
                name: named(&owner, &name.unwrap_or_default()),
                file,
            });
        } else {
            skills_in(&folder, &owner, listed);
        }
    }
    match plugin.paths("commands") {
        None => commands_in(&plugin.folder.join("commands"), &owner, listed),
        Some(paths) => {
            for path in paths {
                if path.is_dir() {
                    commands_in(&path, &owner, listed);
                } else {
                    command(path, &owner, listed);
                }
            }
        }
    }
}
