mod config;
mod kept;
mod place;
mod usual;

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

pub use kept::keep_trust_in;
pub(crate) use place::Place;

use crate::error::GitError;
use config::Found;

static READ: LazyLock<Mutex<HashMap<PathBuf, Found>>> = LazyLock::new(Mutex::default);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FolderCommand {
    pub module: String,
    pub name: String,
    pub runs: String,
}

impl fmt::Display for FolderCommand {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.module.is_empty() {
            write!(out, "{}: ", self.module)?;
        }
        write!(out, "{} = {}", self.name, self.runs)
    }
}

pub fn untrusted_commands(folder: &Path) -> Vec<FolderCommand> {
    match allows_around(folder) {
        Err(GitError::Untrusted(commands)) => commands,
        _ => Vec::new(),
    }
}

pub fn trust(folder: &Path, commands: &[FolderCommand]) -> Result<(), GitError> {
    let place =
        Place::around(folder).ok_or_else(|| GitError::NotARepository(folder.to_path_buf()))?;
    Ok(kept::keep(&place.common, commands)?)
}

pub(crate) fn allows_around(folder: &Path) -> Result<(), GitError> {
    Place::around(folder).map_or(Ok(()), |place| allows(&place))
}

pub(crate) fn allows(place: &Place) -> Result<(), GitError> {
    let found = commands_of(place)?;
    if found.is_empty() {
        return Ok(());
    }
    match kept::unanswered(&place.common, found) {
        waits if waits.is_empty() => Ok(()),
        waits => Err(GitError::Untrusted(waits)),
    }
}

fn commands_of(place: &Place) -> Result<Vec<FolderCommand>, GitError> {
    let read = || READ.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = read().get(&place.git_dir)
        && known.still_stands(place)
    {
        return Ok(known.commands.clone());
    }
    let found = config::read(place)?;
    let commands = found.commands.clone();
    read().insert(place.git_dir.clone(), found);
    Ok(commands)
}

#[cfg(test)]
mod tests;
