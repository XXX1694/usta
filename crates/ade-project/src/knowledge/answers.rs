use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::alike::are_alike;
use crate::safe::{private_folder, replace_as};

const REFUSED: &str = "refused-rules";
const KEPT: &str = "kept-rules";
const MOST: usize = 200;
const PRIVATE: u32 = 0o600;
const APART: char = '\t';

fn list_of(home: &Path, answer: &str, project: &str) -> PathBuf {
    home.join(answer).join(format!("{project}.txt"))
}

fn known_in(list: &Path) -> Vec<String> {
    let text = fs::read_to_string(list).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

fn remember(list: &Path, line: String, is_over: impl Fn(&str) -> bool) -> io::Result<()> {
    let mut known = known_in(list);
    known.retain(|known| !is_over(known));
    known.push(line);
    let spare = known.len().saturating_sub(MOST);
    if let Some(folder) = list.parent() {
        private_folder(folder)?;
    }
    let text = format!("{}\n", known[spare..].join("\n"));
    replace_as(list, text.as_bytes(), Some(PRIVATE))
}

pub fn refused_rules(home: &Path, project: &str) -> Vec<String> {
    known_in(&list_of(home, REFUSED, project))
}

pub fn refuse_rule(home: &Path, project: &str, rule: &str) -> io::Result<()> {
    let list = list_of(home, REFUSED, project);
    remember(&list, rule.to_owned(), |known| known == rule)
}

pub fn was_refused(refused: &[String], rule: &str) -> bool {
    refused.iter().any(|known| are_alike(known, rule))
}

pub fn remember_kept(home: &Path, project: &str, offer: &str, file: &Path) -> io::Result<()> {
    let line = format!("{offer}{APART}{}", file.display());
    let is_of_it = |known: &str| known.split(APART).next() == Some(offer);
    remember(&list_of(home, KEPT, project), line, is_of_it)
}

pub fn kept_of(home: &Path, project: &str, offer: &str) -> Option<PathBuf> {
    let known = known_in(&list_of(home, KEPT, project));
    known.iter().find_map(|line| {
        let (of, file) = line.split_once(APART)?;
        (of == offer).then(|| PathBuf::from(file))
    })
}
