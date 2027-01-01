use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::leads_outside;
use serde_json::{Map, Value};

use super::before::{Shelf, Was};
use super::layout;
use super::out_of_git::{self, Line};
use super::steps::{Does, OfTheLine, Steps, Then};
use super::trees::{self, States, Trees};
use super::{Health, Installer, unusable};
use crate::error::BridgeError;

const ONLY_TO_BE_READ: &str = "it may only be read, and Usta leaves such a file alone";
const OLD_LINES_BEHIND: &str = "it is a link, and the file behind it holds lines of an older Usta: \
     take every hook that names usta-hook out of it, or put a file in the place of the link";

enum Left {
    Back(String),
    Gone,
    Trimmed(String),
    Rest(String),
}

impl Installer {
    pub fn would_install(&self, root: &Path) -> Result<Steps, BridgeError> {
        let path = Self::settings_path(root);
        if is_a_link(&path) {
            return Err(self.why_not_through(&path, root));
        }
        if leads_outside(root, &path) {
            return Err(is_no_file_of_its_own(&path));
        }
        let found = text_of(&path)?;
        let mut settings = parsed(&path, found.as_deref())?;
        let had_ours = self.holds_ours(&settings);
        if !had_ours && ade_project::may_only_be_read(&path) {
            return Err(unusable(&path, ONLY_TO_BE_READ));
        }
        let stood = settings.clone();
        let bare = self.trimmed(found.as_deref(), &mut settings);
        self.adds_its_groups(&path, &mut settings)?;
        let text = match (&found, bare) {
            (Some(found), _) if stood == settings => found.clone(),
            (_, Some(bare)) => match layout::with_ours(&bare, &self.groups(), &settings) {
                Some(text) => text,
                None => pretty(&path, &settings)?,
            },
            (_, None) => pretty(&path, &settings)?,
        };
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
        let trees = Trees::of(root);
        let hidden = trees.as_ref();
        let hidden = hidden.and_then(|trees| out_of_git::keeps_out(root, trees, &mut steps));
        let noted_at = trees.and_then(|trees| trees.noted_apart_from(root));
        let excluded = hidden.filter(|_| noted_at.is_none());
        steps.comes = hidden.map(|excluded| OfTheLine { excluded, noted_at });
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

    fn why_not_through(&self, link: &Path, root: &Path) -> BridgeError {
        match (read(link), self.health(root)) {
            (Err(mistake), _) if link.exists() => mistake,
            (Ok(_), Health::Outdated) => unusable(link, OLD_LINES_BEHIND),
            _ => is_no_file_of_its_own(link),
        }
    }

    pub fn would_remove(&self, root: &Path) -> Result<Steps, BridgeError> {
        self.would_remove_but(root, &[])
    }

    pub fn would_remove_all(&self, roots: &[PathBuf]) -> Vec<Result<Steps, BridgeError>> {
        let plans = roots.iter().map(|root| self.would_remove(root));
        let plans: Vec<Result<Steps, BridgeError>> = plans.collect();
        let left_with_another: Vec<PathBuf> = plans
            .iter()
            .flatten()
            .flat_map(|steps| {
                steps
                    .copies()
                    .map(Path::to_path_buf)
                    .chain(steps.unread_copies().iter().cloned())
            })
            .collect();
        let own = |(root, _): &(&PathBuf, _)| !trees::is_one_of(root, &left_with_another);
        let plans = roots.iter().zip(plans).filter(own);
        plans.map(|(_, plan)| plan).collect()
    }

    pub fn would_remove_but(&self, root: &Path, kept: &[PathBuf]) -> Result<Steps, BridgeError> {
        let trees = Trees::of(root);
        let (left, beside): (Vec<PathBuf>, Vec<PathBuf>) = match &trees {
            Some(trees) if trees.leads => {
                let copies = trees.copies.iter().cloned();
                copies.partition(|copy| !trees::is_one_of(copy, kept))
            }
            Some(trees) => (Vec::new(), trees.beside().cloned().collect()),
            None => (Vec::new(), Vec::new()),
        };
        let left = left.into_iter();
        let left = left.map(|copy| (self.would_leave(&copy), copy));
        let left: Vec<(Result<Steps, BridgeError>, PathBuf)> = left.collect();
        let a_copy_keeps_its_file = left.iter().any(|(steps, copy)| {
            let settings = Self::settings_path(copy);
            let goes = |steps: &Steps| steps.does_to(&settings) == Some(Does::Removes);
            settings.is_file() && !steps.as_ref().is_ok_and(goes)
        });
        let has_a_file = |tree: &PathBuf| Self::settings_path(tree).is_file();
        let a_tree_needs_the_line = a_copy_keeps_its_file || beside.iter().any(has_a_file);
        let mut steps = self.would_leave(root)?;
        if let Some(trees) = &trees {
            self.lets_the_line_go((root, trees), a_tree_needs_the_line, &mut steps);
            steps.not_its_copies.clone_from(&trees.strangers);
        } else {
            steps.may_have_copies = trees::may_have_copies_nobody_finds(root);
        }
        let (of_the_copies, unread): (Vec<_>, Vec<_>) =
            left.into_iter().partition(|(plan, _)| plan.is_ok());
        steps.of_the_copies = of_the_copies
            .into_iter()
            .filter_map(|(plan, _)| plan.ok())
            .collect();
        steps.unread_copies = unread.into_iter().map(|(_, copy)| copy).collect();
        Ok(steps)
    }

    fn would_leave(&self, root: &Path) -> Result<Steps, BridgeError> {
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
                let trimmed = self.trimmed(Some(found), &mut rest);
                match self.leaves(&was, &path, &rest, trimmed)? {
                    Left::Back(text) if &text == found => {}
                    Left::Back(text) => steps.puts(path.clone(), text, Does::GivesBack),
                    Left::Trimmed(text) => steps.puts(path.clone(), text, Does::Trims),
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
        steps.then = match old {
            Some(_) => Then::Forgets,
            None => Then::Keeps,
        };
        match trees::earlier_states(root) {
            States::Go(git) => steps.takes_the_states(git),
            States::Stay => steps.keeps_states = true,
            States::HoldMore { own, stranger } => {
                steps.keeps_states = true;
                steps.holds_more = Some((own, stranger));
            }
            States::None => {}
        }
        Ok(steps)
    }

    fn leaves(
        &self,
        was: &Was,
        path: &Path,
        rest: &Map<String, Value>,
        trimmed: Option<String>,
    ) -> Result<Left, BridgeError> {
        let stood = |text: &str| {
            let mut theirs = parsed(path, Some(text)).ok()?;
            self.strip(&mut theirs);
            Some(theirs)
        };
        Ok(match was {
            Was::Held(text) if stood(text).as_ref() == Some(rest) => Left::Back(text.clone()),
            Was::Absent { .. } if rest.is_empty() => Left::Gone,
            Was::Held(_) | Was::Unknown | Was::Absent { .. } => match trimmed {
                Some(text) => Left::Trimmed(text),
                None => Left::Rest(pretty(path, rest)?),
            },
        })
    }

    fn trimmed(&self, found: Option<&str>, settings: &mut Map<String, Value>) -> Option<String> {
        let line_is_ours = self.has_our_line(settings);
        self.strip(settings);
        layout::without_ours(found?, line_is_ours, settings)
    }

    fn lets_the_line_go(
        &self,
        (root, trees): (&Path, &Trees),
        a_tree_needs_it: bool,
        steps: &mut Steps,
    ) {
        let noted = steps.shelf.holds(&trees.home);
        let noted = noted.and_then(|noted| noted.excluded);
        let was_here = steps.does_to(&Self::settings_path(root)).is_some();
        let is_a_question = noted.is_none() && was_here;
        let could_go = is_a_question && out_of_git::could_go(trees, a_tree_needs_it);
        let is_taken = could_go && self.takes_unmarked_lines;
        let excluded = noted.or(is_taken.then_some(out_of_git::UNMARKED));
        let line = out_of_git::lets_go(trees, excluded, a_tree_needs_it, steps);
        steps.keeps_the_line = line != Line::Taken && out_of_git::holds_the_line(trees);
        steps.keeps_its_own_line = line == Line::Kept && steps.keeps_the_line;
        steps.keeps_an_unmarked_line = could_go && !is_taken;
        let noted_at = trees.noted_apart_from(root);
        if let (Line::Kept, Then::Forgets, None) = (line, &steps.then, &noted_at) {
            steps.then = Then::Notes(Was::Unknown, excluded);
        }
        steps.goes = excluded.map(|excluded| OfTheLine { excluded, noted_at });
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
