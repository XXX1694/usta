use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use super::memory::{INDEX, index_read, memory_folder};
use super::places::{Places, real};
use super::settings::{Settings, State};
use super::weight::tokens;
use crate::error::ProjectError;
use crate::frontmatter::{split, value_in};
use crate::safe::replace;

const FIRST_LINES: usize = 3;
const DEEPEST_FOLDER: usize = 3;
const TRIES: usize = 3;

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

struct Link<'a> {
    from: usize,
    target: &'a str,
}

fn links_in(line: &str) -> Vec<Link<'_>> {
    let mut found = Vec::new();
    let mut seen = 0;
    while let Some(named) = line[seen..].find("](").map(|at| seen + at) {
        let leads = named + 2;
        let Some(ends) = line[leads..].find(')').map(|at| leads + at) else {
            break;
        };
        if let Some(from) = begins_at(&line[seen..named]) {
            found.push(Link {
                from: seen + from,
                target: line[leads..ends].trim().trim_start_matches("./"),
            });
        }
        seen = ends + 1;
    }
    found
}

fn begins_at(before: &str) -> Option<usize> {
    let mut inner = 0usize;
    for (at, letter) in before.char_indices().rev() {
        match letter {
            ']' => inner += 1,
            '[' if inner == 0 => return Some(at),
            '[' => inner -= 1,
            _ => {}
        }
    }
    None
}

fn links_of(index: &str) -> Vec<(usize, String)> {
    let is_a_note = |link: &Link| link.target.ends_with(".md") && !link.target.contains("://");
    let mut found = Vec::new();
    for (at, line) in index.lines().enumerate() {
        let notes = links_in(line).into_iter().filter(is_a_note);
        found.extend(notes.map(|link| (at + 1, link.target.to_owned())));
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
    pub fn index_file(&self) -> PathBuf {
        self.folder.join(INDEX)
    }

    pub fn line_for(&self, note: &Note) -> Option<String> {
        let inside = note.file.strip_prefix(&self.folder).ok()?;
        let link = format!("- [{}]({})", note.name, inside.to_string_lossy());
        (!note.is_in_the_index).then(|| match note.about.as_str() {
            "" => link,
            about => format!("{link}: {about}"),
        })
    }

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
    let index = real(&folder.join(INDEX));
    let unwritable = |path: &Path| {
        let path = path.to_path_buf();
        move |source| ProjectError::Unwritable { path, source }
    };
    if index.is_file() {
        take_out(&index, &name).map_err(unwritable(&index))?;
    }
    if !file.exists() {
        return Ok(());
    }
    throw_away(file).map_err(unwritable(file))
}

fn take_out(index: &Path, name: &str) -> io::Result<()> {
    for _ in 0..TRIES {
        let text = fs::read_to_string(index)?;
        let kept = without(&text, name);
        if kept == text {
            return Ok(());
        }
        if fs::read_to_string(index)? == text {
            return replace(index, &kept);
        }
    }
    Err(io::ErrorKind::ResourceBusy.into())
}

fn without(index: &str, name: &str) -> String {
    let mut kept = String::with_capacity(index.len());
    for line in index.split_inclusive('\n') {
        let links = links_in(line);
        let own = links.iter().filter(|link| link.target == name).count();
        match own {
            0 => kept.push_str(line),
            own if own == links.len() => {}
            _ => kept.push_str(&without_link(line, &links, name)),
        }
    }
    kept
}

fn without_link(line: &str, links: &[Link<'_>], name: &str) -> String {
    let mut kept = String::with_capacity(line.len());
    let mut seen = 0;
    for (at, link) in links.iter().enumerate() {
        if link.target == name {
            kept.push_str(&line[seen..link.from]);
            seen = links.get(at + 1).map_or(line.len(), |next| next.from);
        }
    }
    kept.push_str(&line[seen..]);
    let ends = &line[line.trim_end_matches(['\r', '\n']).len()..];
    let kept = kept.trim_end().trim_end_matches([',', ';']);
    format!("{kept}{ends}")
}
