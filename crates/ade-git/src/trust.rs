mod config;
mod kept;
mod place;
mod usual;

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

pub use kept::{forget_trust, keep_trust_in, trusted_folders};
pub(crate) use place::Place;

use ade_core::asked::revealed;

use crate::error::GitError;
use config::{Found, Known};

const LONGEST: usize = 4_000;
const WIDEST_GAP: usize = 4;
const NEW_LINE: char = '\n';

static READ: LazyLock<Mutex<HashMap<[PathBuf; 2], Found>>> = LazyLock::new(Mutex::default);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FolderCommand {
    pub module: String,
    pub name: String,
    pub runs: String,
}

impl fmt::Display for FolderCommand {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.module.is_empty() {
            write!(out, "{}: ", in_sight(&self.module))?;
        }
        write!(out, "{} = {}", in_sight(&self.name), in_sight(&self.runs))
    }
}

fn in_sight(told: &str) -> String {
    let (mut shown, mut blanks) = (String::new(), 0);
    let mut letters = told.chars();
    for letter in letters.by_ref().take(LONGEST) {
        if letter.is_whitespace() && letter != NEW_LINE {
            blanks += 1;
            continue;
        }
        shown.push_str(&gap(std::mem::take(&mut blanks)));
        match letter {
            NEW_LINE => shown.push('⏎'),
            letter => shown.push(letter),
        }
    }
    shown.push_str(&gap(blanks));
    match letters.count() {
        0 => revealed(&shown).into_owned(),
        more => format!("{}⟨+{more}⟩", revealed(&shown)),
    }
}

fn gap(blanks: usize) -> String {
    match blanks {
        0..=WIDEST_GAP => " ".repeat(blanks),
        more => format!(" ⟨␣×{more}⟩ "),
    }
}

pub fn untrusted_commands(folder: &Path) -> Vec<FolderCommand> {
    match allows_around(folder) {
        Err(GitError::Untrusted(commands)) => commands,
        _ => Vec::new(),
    }
}

pub fn may_run_git(folder: &Path) -> bool {
    allows_around(folder).is_ok()
}

pub fn trust(folder: &Path, commands: &[FolderCommand]) -> Result<(), GitError> {
    let place =
        Place::around(folder).ok_or_else(|| GitError::NotARepository(folder.to_path_buf()))?;
    Ok(kept::keep(&place.common, commands)?)
}

pub(crate) fn allows_around(folder: &Path) -> Result<(), GitError> {
    let Some(place) = Place::around(folder) else {
        return Ok(());
    };
    allows(&place)?;
    match known_of(&place)?.unread_index {
        Some(index) => Err(GitError::Unreadable(index)),
        None => Ok(()),
    }
}

pub(crate) fn allows(place: &Place) -> Result<(), GitError> {
    let found = known_of(place)?.commands;
    if found.is_empty() {
        return Ok(());
    }
    match kept::unanswered(&place.common, found) {
        waits if waits.is_empty() => Ok(()),
        waits => Err(GitError::Untrusted(waits)),
    }
}

fn known_of(place: &Place) -> Result<Known, GitError> {
    let read = || READ.lock().unwrap_or_else(PoisonError::into_inner);
    let name = [place.git_dir.clone(), place.common.clone()];
    if let Some(known) = read().get(&name)
        && known.still_stands()
    {
        return Ok(known.told.clone());
    }
    let found = config::read(place)?;
    let told = found.told.clone();
    read().insert(name, found);
    Ok(told)
}

#[cfg(test)]
mod tests;
