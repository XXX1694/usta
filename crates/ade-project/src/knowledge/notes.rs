use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use super::memory::{INDEX, index_read, memory_folder};
use super::places::Places;
use super::settings::{Settings, State};
use super::weight::tokens;
use crate::error::ProjectError;
use crate::frontmatter::{split, value_in};
use crate::safe::replace;

const FIRST_LINES: usize = 3;
const DEEPEST_FOLDER: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    AboutYou,
    HowToWork,
    AboutTheProject,
    WhereToLook,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub name: String,
    pub about: String,
    pub kind: Option<NoteKind>,
    pub file: PathBuf,
    pub modified: Option<SystemTime>,
    pub tokens: usize,
    pub is_in_the_index: bool,
    pub begins: Vec<String>,
    pub points_to: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lost {
    pub line: usize,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memory {
    pub folder: PathBuf,
    pub is_on: bool,
    pub index: Option<PathBuf>,
    pub left_out: usize,
    pub notes: Vec<Note>,
    pub lost: Vec<Lost>,
}

pub fn memory(places: &Places) -> Memory {
    let settings = Settings::read(places);
    let state = State::read(places);
    let folder = memory_folder(places, &settings, &state);
    let index = folder.join(INDEX);
    let listed = fs::read_to_string(&index).ok();
    let text = listed.as_deref().unwrap_or_default();
    let named = links_of(text);
    let mut notes: Vec<Note> = super::page::markdown_in(&folder, DEEPEST_FOLDER)
        .into_iter()
        .filter(|file| *file != index)
        .filter_map(|file| note(&folder, file, &named))
        .collect();
    notes.sort_by(|left, right| {
        right
            .modified
            .cmp(&left.modified)
            .then_with(|| left.name.cmp(&right.name))
    });
    let lost = named
        .iter()
        .filter(|(_, name)| !folder.join(name).is_file())
        .map(|(line, name)| Lost {
            line: *line,
            name: name.clone(),
        })
        .collect();
    Memory {
        is_on: settings.last("autoMemoryEnabled") != Some(&Value::Bool(false)),
        left_out: index_read(text).1,
        index: listed.is_some().then_some(index),
        folder,
        notes,
        lost,
    }
}

fn note(folder: &Path, file: PathBuf, named: &[(usize, String)]) -> Option<Note> {
    let text = fs::read_to_string(&file).ok()?;
    let (head, body) = split(&text).unwrap_or(("", text.as_str()));
    let inside = file.strip_prefix(folder).ok()?.to_string_lossy();
    let kind = value_in(head, "type").or_else(|| nested(head, "type"));
    let stem = inside.trim_end_matches(".md");
    Some(Note {
        name: value_in(head, "name").unwrap_or_else(|| stem.to_owned()),
        about: value_in(head, "description").unwrap_or_default(),
        kind: kind.as_deref().and_then(kind_of),
        modified: fs::metadata(&file).and_then(|found| found.modified()).ok(),
        tokens: tokens(&text),
        is_in_the_index: named.iter().any(|(_, name)| *name == inside),
        begins: body
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .take(FIRST_LINES)
            .map(str::to_owned)
            .collect(),
        points_to: pointed_from(&text),
        file,
    })
}

fn nested(head: &str, key: &str) -> Option<String> {
    head.lines()
        .filter(|line| line.starts_with(char::is_whitespace))
        .find_map(|line| value_in(line.trim_start(), key))
}

fn kind_of(said: &str) -> Option<NoteKind> {
    match said {
        "user" => Some(NoteKind::AboutYou),
        "feedback" => Some(NoteKind::HowToWork),
        "project" => Some(NoteKind::AboutTheProject),
        "reference" => Some(NoteKind::WhereToLook),
        _ => None,
    }
}

fn links_of(index: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (at, line) in index.lines().enumerate() {
        let mut rest = line;
        while let Some((_, after)) = rest.split_once("](") {
            let Some((target, then)) = after.split_once(')') else {
                break;
            };
            let target = target.trim().trim_start_matches("./");
            if target.ends_with(".md") && !target.contains("://") {
                found.push((at + 1, target.to_owned()));
            }
            rest = then;
        }
    }
    found
}

fn pointed_from(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some((_, after)) = rest.split_once("[[") {
        let Some((name, then)) = after.split_once("]]") else {
            break;
        };
        let name = name.trim().to_owned();
        if !name.contains('\n') && !found.contains(&name) {
            found.push(name);
        }
        rest = then;
    }
    found
}

impl Memory {
    pub fn pointing_to(&self, note: &Note) -> Vec<&str> {
        let stem = note.file.file_stem().map(|stem| stem.to_string_lossy());
        let is_named = |name: &String| *name == note.name || Some(name.as_str()) == stem.as_deref();
        self.notes
            .iter()
            .filter(|other| other.file != note.file && other.points_to.iter().any(is_named))
            .map(|other| other.name.as_str())
            .collect()
    }
}

pub fn forget(
    folder: &Path,
    file: &Path,
    throw_away: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), ProjectError> {
    let Ok(inside) = file.strip_prefix(folder) else {
        return Err(ProjectError::LeadsOutside {
            path: file.to_path_buf(),
        });
    };
    let name = inside.to_string_lossy();
    let index = folder.join(INDEX);
    let unwritable = |path: &Path| {
        let path = path.to_path_buf();
        move |source| ProjectError::Unwritable { path, source }
    };
    if let Ok(text) = fs::read_to_string(&index) {
        let kept = without(&text, &name);
        if kept != text {
            replace(&index, &kept).map_err(unwritable(&index))?;
        }
    }
    if !file.exists() {
        return Ok(());
    }
    throw_away(file).map_err(unwritable(file))
}

fn without(index: &str, name: &str) -> String {
    let named: Vec<usize> = links_of(index)
        .into_iter()
        .filter(|(_, target)| target == name)
        .map(|(line, _)| line)
        .collect();
    index
        .split_inclusive('\n')
        .enumerate()
        .filter(|(at, _)| !named.contains(&(at + 1)))
        .map(|(_, line)| line)
        .collect()
}
