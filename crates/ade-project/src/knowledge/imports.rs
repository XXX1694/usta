use std::path::{Component, Path, PathBuf};

use super::lines::{lines, without_code};

const SIGN: char = '@';
const HOME: &str = "~/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    pub path: String,
    pub line: usize,
}

pub fn imports(text: &str) -> Vec<Import> {
    let mut found = Vec::new();
    for line in lines(text).into_iter().filter(|line| !line.is_code) {
        for path in named_in(&without_code(line.text)) {
            found.push(Import {
                path,
                line: line.number,
            });
        }
    }
    found
}

fn named_in(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut letters = line.chars().peekable();
    let mut is_a_word_begun = false;
    while let Some(letter) = letters.next() {
        if letter != SIGN || is_a_word_begun {
            is_a_word_begun = !letter.is_whitespace();
            continue;
        }
        is_a_word_begun = true;
        let mut path = String::new();
        while let Some(next) = letters.next_if(|next| !next.is_whitespace()) {
            if next == '\\' && letters.next_if_eq(&' ').is_some() {
                path.push(' ');
            } else {
                path.push(next);
            }
        }
        found.extend(usable(&path));
    }
    found
}

fn usable(path: &str) -> Option<String> {
    let path = path.split('#').next().unwrap_or_default();
    let first = path.chars().next()?;
    let is_a_path = match first {
        '~' => path.len() > HOME.len() && path.starts_with(HOME),
        '/' => path.len() > 1,
        '.' | '_' | '-' => true,
        _ => first.is_alphanumeric(),
    };
    is_a_path.then(|| path.to_owned())
}

pub fn leads_to(path: &str, from: &Path, home: &Path) -> PathBuf {
    let whole = match path.strip_prefix(HOME) {
        Some(inside) => home.join(inside),
        None => from.parent().unwrap_or(from).join(path),
    };
    let mut straight = PathBuf::new();
    for part in whole.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => drop(straight.pop()),
            part => straight.push(part),
        }
    }
    straight
}
