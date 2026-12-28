use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::{leads_outside, replace};
use serde_json::{Map, Value};

use super::before::{Excluded, Shelf, Was};
use super::{Installer, out_of_git, unusable};
use crate::error::BridgeError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Does {
    Makes,
    Changes,
    GivesBack,
    Removes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub path: PathBuf,
    pub does: Does,
}

#[derive(Debug)]
enum Puts {
    Folder,
    Text(String),
    Nothing,
}

#[derive(Debug)]
struct Deed {
    step: Step,
    puts: Puts,
}

#[derive(Debug)]
enum Memory {
    Keeps,
    Notes(Was, Option<Excluded>),
    Forgets,
}

#[derive(Debug)]
pub struct Steps {
    root: PathBuf,
    shelf: Shelf,
    deeds: Vec<Deed>,
    memory: Memory,
}

enum Left {
    Back(String),
    Gone,
    Rest(String),
}

impl Steps {
    fn at(root: &Path, shelf: Shelf) -> Self {
        Self {
            root: root.to_path_buf(),
            shelf,
            deeds: Vec::new(),
            memory: Memory::Keeps,
        }
    }

    pub fn told(&self) -> Vec<Step> {
        self.deeds.iter().map(|deed| deed.step.clone()).collect()
    }

    pub fn does_to(&self, path: &Path) -> Option<Does> {
        let deed = self.deeds.iter().find(|deed| deed.step.path == path);
        deed.map(|deed| deed.step.does)
    }

    pub fn are_done(self) -> Result<(), BridgeError> {
        if let Memory::Notes(settings, excluded) = &self.memory {
            let kept = self.shelf.keeps(&self.root, settings.clone(), *excluded);
            if let Err(error) = kept {
                tracing::warn!(%error, "what stood in the settings before Usta was not kept");
            }
        }
        for deed in &self.deeds {
            deed.is_done()?;
        }
        if matches!(self.memory, Memory::Forgets) {
            self.shelf.forgets(&self.root);
        }
        Ok(())
    }

    pub(super) fn puts(&mut self, path: PathBuf, text: String, does: Does) {
        let step = Step { path, does };
        let puts = Puts::Text(text);
        self.deeds.push(Deed { step, puts });
    }

    pub(super) fn takes(&mut self, path: PathBuf) {
        let does = Does::Removes;
        let step = Step { path, does };
        let puts = Puts::Nothing;
        self.deeds.push(Deed { step, puts });
    }

    fn makes_the_folder(&mut self, path: PathBuf) {
        let does = Does::Makes;
        let step = Step { path, does };
        let puts = Puts::Folder;
        self.deeds.push(Deed { step, puts });
    }
}

impl Deed {
    fn is_done(&self) -> io::Result<()> {
        let path = &self.step.path;
        match &self.puts {
            Puts::Folder => fs::create_dir_all(path),
            Puts::Text(text) => replace(path, text),
            Puts::Nothing if path.is_dir() => fs::remove_dir(path),
            Puts::Nothing => fs::remove_file(path),
        }
    }
}

impl Installer {
    pub fn would_install(&self, root: &Path) -> Result<Steps, BridgeError> {
        let path = Self::settings_path(root);
        let found = text_of(&path)?;
        let mut settings = parsed(&path, found.as_deref())?;
        let had_ours = self.holds_ours(&settings);
        self.strip(&mut settings);
        self.adds_its_groups(&path, &mut settings)?;
        let text = pretty(&path, &settings)?;
        if leads_outside(root, &path) {
            return Err(links_out(&path));
        }
        let mut steps = Steps::at(root, Shelf::of(&self.forwarder));
        let folder = path.parent().filter(|folder| !folder.exists());
        if found.as_deref() != Some(text.as_str()) {
            if let Some(folder) = folder {
                steps.makes_the_folder(folder.to_path_buf());
            }
            let does = match found {
                Some(_) => Does::Changes,
                None => Does::Makes,
            };
            steps.puts(path.clone(), text, does);
        }
        let excluded = out_of_git::keeps_out(root, &mut steps);
        let old = steps.shelf.holds(root);
        steps.memory = match (had_ours, old) {
            (false, old) => {
                let folder_too = folder.is_some();
                let was = found.map_or(Was::Absent { folder_too }, Was::Held);
                Memory::Notes(was, excluded.or(old.and_then(|old| old.excluded)))
            }
            (true, Some(old)) if old.excluded.is_none() && excluded.is_some() => {
                Memory::Notes(old.settings, excluded)
            }
            (true, None) if excluded.is_some() => Memory::Notes(Was::Unknown, excluded),
            (true, _) => Memory::Keeps,
        };
        Ok(steps)
    }

    pub fn would_remove(&self, root: &Path) -> Result<Steps, BridgeError> {
        let path = Self::settings_path(root);
        let found = text_of(&path)?;
        let mut steps = Steps::at(root, Shelf::of(&self.forwarder));
        let old = steps.shelf.holds(root);
        let was = old
            .as_ref()
            .map_or(Was::Unknown, |old| old.settings.clone());
        let mut stays = found.is_some();
        if let Some(found) = &found {
            let mut rest = parsed(&path, Some(found))?;
            if self.holds_ours(&rest) {
                self.strip(&mut rest);
                if leads_outside(root, &path) {
                    return Err(links_out(&path));
                }
                match self.leaves(&was, &path, &rest)? {
                    Left::Back(text) if &text == found => {}
                    Left::Back(text) => steps.puts(path.clone(), text, Does::GivesBack),
                    Left::Rest(text) => steps.puts(path.clone(), text, Does::Changes),
                    Left::Gone => {
                        steps.takes(path.clone());
                        stays = false;
                    }
                }
            }
        }
        let made = matches!(was, Was::Absent { folder_too: true });
        let folder = path.parent().filter(|_| made && !stays);
        if let Some(folder) = folder.filter(|folder| holds_nothing_but(folder, &path)) {
            steps.takes(folder.to_path_buf());
        }
        let excluded = old.as_ref().and_then(|old| old.excluded);
        let is_needed = out_of_git::lets_go(root, excluded, &mut steps);
        steps.memory = match (old.is_some(), is_needed) {
            (false, _) => Memory::Keeps,
            (true, true) => Memory::Notes(Was::Unknown, excluded),
            (true, false) => Memory::Forgets,
        };
        Ok(steps)
    }

    fn leaves(
        &self,
        was: &Was,
        path: &Path,
        rest: &Map<String, Value>,
    ) -> Result<Left, BridgeError> {
        let stood = |text: &str| {
            let mut theirs = parsed(path, Some(text)).ok()?;
            self.strip(&mut theirs);
            Some(theirs)
        };
        Ok(match was {
            Was::Held(text) if stood(text).as_ref() == Some(rest) => Left::Back(text.clone()),
            Was::Held(_) => Left::Rest(pretty(path, rest)?),
            Was::Unknown | Was::Absent { .. } if rest.is_empty() => Left::Gone,
            Was::Unknown | Was::Absent { .. } => Left::Rest(pretty(path, rest)?),
        })
    }
}

fn holds_nothing_but(folder: &Path, file: &Path) -> bool {
    let Ok(found) = fs::read_dir(folder) else {
        return false;
    };
    found
        .flatten()
        .all(|entry| entry.path().file_name() == file.file_name())
}

pub(super) fn read(path: &Path) -> Result<Option<Map<String, Value>>, BridgeError> {
    let found = text_of(path)?;
    found.map(|text| parsed(path, Some(&text))).transpose()
}

fn text_of(path: &Path) -> Result<Option<String>, BridgeError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn parsed(path: &Path, text: Option<&str>) -> Result<Map<String, Value>, BridgeError> {
    let text = text.unwrap_or_default();
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(text) {
        Ok(Value::Object(settings)) => Ok(settings),
        Ok(_) => Err(unusable(path, "it is not a JSON object")),
        Err(error) => Err(unusable(path, &error.to_string())),
    }
}

fn pretty(path: &Path, settings: &Map<String, Value>) -> Result<String, BridgeError> {
    let mut text = serde_json::to_string_pretty(settings)
        .map_err(|error| unusable(path, &error.to_string()))?;
    text.push('\n');
    Ok(text)
}

fn links_out(path: &Path) -> BridgeError {
    unusable(path, "it is a link to a place outside the project")
}
