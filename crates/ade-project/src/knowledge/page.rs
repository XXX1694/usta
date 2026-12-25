use std::fs;
use std::path::{Path, PathBuf};

use super::lines::lines;
use super::source::{Loads, NotLoaded, Owner, Sort, Source};
use super::weight::tokens;
use crate::frontmatter::{list_in, split};

const BIGGEST: u64 = 4 * 1024 * 1024;

pub struct Page {
    pub file: PathBuf,
    pub text: String,
}

pub enum Opened {
    Page(Page),
    Not(NotLoaded),
    Gone,
}

pub fn open(file: &Path) -> Opened {
    let Ok(found) = fs::metadata(file) else {
        return Opened::Gone;
    };
    if !found.is_file() {
        return Opened::Gone;
    }
    if found.len() > BIGGEST {
        return Opened::Not(NotLoaded::TooBig);
    }
    match fs::read_to_string(file) {
        Ok(text) => Opened::Page(Page {
            file: file.to_path_buf(),
            text,
        }),
        Err(_) => Opened::Not(NotLoaded::Unreadable),
    }
}

impl Page {
    pub fn said(&self) -> String {
        let mut said = String::with_capacity(self.text.len());
        for line in lines(&self.text) {
            said.push_str(line.text);
            said.push('\n');
        }
        said
    }

    pub fn paths(&self) -> Vec<String> {
        split(&self.text).map_or_else(Vec::new, |(head, _)| list_in(head, "paths"))
    }

    pub fn source(&self, sort: Sort, owner: Owner, name: String, loads: Loads) -> Source {
        let said = self.said();
        Source {
            file: Some(self.file.clone()),
            tokens: Some(tokens(said.trim_end())),
            lines: self.text.lines().count(),
            letters: self.text.chars().count(),
            ..Source::new(sort, owner, name, loads)
        }
    }
}

pub fn markdown_in(folder: &Path, deepest: usize) -> Vec<PathBuf> {
    let mut found = Vec::new();
    walk(folder, deepest, &mut found);
    found
}

fn walk(folder: &Path, left: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort_unstable();
    for path in entries {
        if path.is_dir() {
            if left > 0 {
                walk(&path, left - 1, found);
            }
        } else if path.extension().is_some_and(|kind| kind == "md") {
            found.push(path);
        }
    }
}
