use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::leads_outside;
use serde_json::{Map, Value};

use super::before::{Shelf, Was};
use super::out_of_git::{self, Line};
use super::steps::{Does, Steps, Then};
use super::{Installer, unusable};
use crate::error::BridgeError;

enum Left {
    Back(String),
    Gone,
    Rest(String),
}

impl Installer {
    pub fn would_install(&self, root: &Path) -> Result<Steps, BridgeError> {
        let path = Self::settings_path(root);
        if is_a_link(&path) || leads_outside(root, &path) {
            return Err(is_no_file_of_its_own(&path));
        }
        let found = text_of(&path)?;
        let mut settings = parsed(&path, found.as_deref())?;
        let had_ours = self.holds_ours(&settings);
        self.strip(&mut settings);
        self.adds_its_groups(&path, &mut settings)?;
        let text = pretty(&path, &settings)?;
        let mut steps = Steps::at(root, &path, Shelf::of(&self.forwarder));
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
        steps.first = match (had_ours, old) {
            (false, old) => {
                let folder_too = folder.is_some();
                let was = found.map_or(Was::Absent { folder_too }, Was::Held);
                Some((was, excluded.or(old.and_then(|old| old.excluded))))
            }
            (true, Some(old)) if old.excluded.is_none() && excluded.is_some() => {
                Some((old.settings, excluded))
            }
            (true, None) if excluded.is_some() => Some((Was::Unknown, excluded)),
            (true, _) => None,
        };
        Ok(steps)
    }

    pub fn would_remove(&self, root: &Path) -> Result<Steps, BridgeError> {
        let copies = out_of_git::copies_of(root).into_iter();
        let left = copies.map(|copy| (self.would_leave(&copy, false), copy));
        let left: Vec<(Result<Steps, BridgeError>, PathBuf)> = left.collect();
        let a_copy_needs_the_line = left.iter().any(|(steps, copy)| {
            let settings = Self::settings_path(copy);
            let goes = |steps: &Steps| steps.does_to(&settings) == Some(Does::Removes);
            settings.is_file() && !steps.as_ref().is_ok_and(goes)
        });
        let mut steps = self.would_leave(root, a_copy_needs_the_line)?;
        steps.of_the_copies = left
            .into_iter()
            .filter_map(|(steps, _)| steps.ok())
            .collect();
        Ok(steps)
    }

    fn would_leave(&self, root: &Path, a_copy_needs_the_line: bool) -> Result<Steps, BridgeError> {
        let path = Self::settings_path(root);
        let found = text_of(&path)?;
        let mut steps = Steps::at(root, &path, Shelf::of(&self.forwarder));
        let old = steps.shelf.holds(root);
        let was = old
            .as_ref()
            .map_or(Was::Unknown, |old| old.settings.clone());
        let mut stays = found.is_some();
        if let Some(found) = &found {
            let mut rest = parsed(&path, Some(found))?;
            if self.holds_ours(&rest) {
                if is_a_link(&path) || leads_outside(root, &path) {
                    return Err(is_no_file_of_its_own(&path));
                }
                self.strip(&mut rest);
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
        let line = out_of_git::lets_go(root, excluded, a_copy_needs_the_line, &mut steps);
        steps.keeps_the_line = line != Line::Taken && out_of_git::holds_the_line(root);
        steps.keeps_its_own_line = line == Line::Kept && steps.keeps_the_line;
        steps.then = match (old.is_some(), line) {
            (false, _) => Then::Keeps,
            (true, Line::Kept) => Then::Notes(Was::Unknown, excluded),
            (true, Line::Taken | Line::NotThere) => Then::Forgets,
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

pub(super) fn is_a_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_symlink())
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

fn is_no_file_of_its_own(path: &Path) -> BridgeError {
    unusable(path, "it is a link, and Usta writes through no link")
}
