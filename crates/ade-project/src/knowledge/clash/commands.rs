use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::settings::object_in;
use super::text::{Said, Text};
use super::{About, Clash, Ground, Spot};

const PACKAGE: &str = "package.json";
const MAKEFILES: [&str; 3] = ["GNUmakefile", "makefile", "Makefile"];
const JUSTFILES: [&str; 3] = ["justfile", "Justfile", ".justfile"];
const MOST_PACKAGES: usize = 200;
const ELSEWHERE: [&str; 9] = [
    "cd ",
    "--filter",
    "-w ",
    "--workspace",
    "--prefix",
    "--cwd",
    "-c ",
    "folder",
    "directory",
];
const MAY_BE_ABSENT: [&str; 10] = [
    "exampl",
    "e.g",
    "such as",
    "for instance",
    "if ",
    "наприм",
    "пример",
    "если",
    "папк",
    "каталог",
];

enum Runner {
    Script,
    Make,
    Just,
}

struct Wanted<'a> {
    runner: Runner,
    name: &'a str,
}

struct Known {
    names: HashSet<String>,
    file: PathBuf,
}

pub fn commands(texts: &[&Text], ground: &Ground) -> Vec<Clash> {
    let mut found = Vec::new();
    let mut met = HashSet::new();
    let scripts = scripts(ground);
    let targets = known_in(ground, &MAKEFILES, target_names);
    let recipes = known_in(ground, &JUSTFILES, recipe_names);
    for text in texts {
        for said in &text.said {
            for command in &said.code {
                let Some(wanted) = wanted(command) else {
                    continue;
                };
                let known = match wanted.runner {
                    Runner::Script => &scripts,
                    Runner::Make => &targets,
                    Runner::Just => &recipes,
                };
                let Some(known) = known
                    .as_ref()
                    .filter(|known| !known.names.contains(wanted.name))
                else {
                    continue;
                };
                let command = short(command, wanted.name);
                if met.contains(&command) || is_about_another_place(said, ground) {
                    continue;
                }
                met.insert(command.clone());
                let place = ground.places.name_of(&known.file);
                found.push(Clash {
                    about: About::NoCommand { command, place },
                    spots: vec![Spot::of(text.source, said.number, said.text)],
                });
            }
        }
    }
    found
}

fn short(command: &str, name: &str) -> String {
    let end = command
        .find(name)
        .map_or(command.len(), |at| at + name.len());
    command[..end].to_owned()
}

fn is_about_another_place(said: &Said, ground: &Ground) -> bool {
    said.has(&ELSEWHERE) || said.has(&MAY_BE_ABSENT) || names_a_folder(said, ground)
}

fn names_a_folder(said: &Said, ground: &Ground) -> bool {
    !said.is_code
        && said.code.iter().any(|code| {
            let folder = code.trim_start_matches("./").trim_end_matches('/');
            let is_inside = |file: &String| {
                let rest = file.strip_prefix(folder);
                rest.is_some_and(|rest| rest.starts_with('/'))
            };
            !folder.is_empty() && !folder.contains(' ') && ground.tree.iter().any(is_inside)
        })
}

fn wanted(command: &str) -> Option<Wanted<'_>> {
    let mut words = command.split_whitespace();
    let runner = match words.next()? {
        "npm" | "pnpm" | "yarn" | "bun" => {
            words.next().filter(|word| *word == "run")?;
            Runner::Script
        }
        "make" => Runner::Make,
        "just" => Runner::Just,
        _ => return None,
    };
    let name = words.next()?;
    let is_a_name = name.starts_with(|letter: char| letter.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-_:.".contains(letter))
        && !name.ends_with(['.', ':']);
    is_a_name.then_some(Wanted { runner, name })
}

fn scripts(ground: &Ground) -> Option<Known> {
    let root = ground.places.root.join(PACKAGE);
    let inner = ground
        .tree
        .iter()
        .filter(|file| file.ends_with("/package.json") && !file.contains("node_modules/"))
        .take(MOST_PACKAGES)
        .map(|file| ground.places.root.join(file));
    let mut names = HashSet::new();
    for file in std::iter::once(root.clone()).chain(inner) {
        let said = object_in(&file).ok().flatten().unwrap_or_default();
        let scripts = said.get("scripts").and_then(Value::as_object);
        names.extend(
            scripts
                .into_iter()
                .flat_map(|scripts| scripts.keys().cloned()),
        );
    }
    root.is_file().then_some(Known { names, file: root })
}

fn known_in(
    ground: &Ground,
    files: &[&str],
    names_in: fn(&str) -> Option<HashSet<String>>,
) -> Option<Known> {
    let entries = fs::read_dir(&ground.places.root).ok()?;
    let there: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    let name = files
        .iter()
        .find(|name| there.iter().any(|file| file == *name))?;
    let file = ground.places.root.join(name);
    let names = names_in(&read(&file)?)?;
    Some(Known { names, file })
}

fn read(file: &Path) -> Option<String> {
    fs::read_to_string(file).ok()
}

fn target_names(text: &str) -> Option<HashSet<String>> {
    let mut names = HashSet::new();
    for line in text.lines() {
        let begins = line.trim_start();
        let is_open = ["include ", "-include ", "sinclude ", "$(eval"];
        if is_open.iter().any(|word| begins.starts_with(word)) {
            return None;
        }
        if line.starts_with(['\t', ' ', '#']) {
            continue;
        }
        let Some((left, right)) = line.split_once(':') else {
            continue;
        };
        if right.starts_with('=') || right.starts_with(":=") || left.contains('=') {
            continue;
        }
        if left.contains(['%', '$']) {
            return None;
        }
        names.extend(left.split_whitespace().map(str::to_owned));
    }
    Some(names)
}

fn recipe_names(text: &str) -> Option<HashSet<String>> {
    let mut names = HashSet::new();
    for line in text.lines() {
        if ["import ", "import? ", "mod "]
            .iter()
            .any(|word| line.starts_with(word))
        {
            return None;
        }
        if line.starts_with(['\t', ' ', '#', '[']) {
            continue;
        }
        if let Some(alias) = line.strip_prefix("alias ") {
            names.extend(alias.split(":=").next().map(|name| name.trim().to_owned()));
            continue;
        }
        let Some((left, right)) = line.split_once(':') else {
            continue;
        };
        if !right.starts_with('=') {
            let name = left.trim_start_matches('@').split_whitespace().next();
            names.extend(name.map(str::to_owned));
        }
    }
    Some(names)
}
