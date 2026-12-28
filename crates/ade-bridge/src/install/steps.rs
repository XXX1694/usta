use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::replace;

use super::before::{Before, Excluded, Shelf, Was};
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
pub(super) enum Then {
    Keeps,
    Notes(Was, Option<Excluded>),
    Forgets,
}

#[derive(Debug)]
pub struct Steps {
    root: PathBuf,
    settings: PathBuf,
    pub(super) shelf: Shelf,
    deeds: Vec<Deed>,
    pub(super) of_the_copies: Vec<Steps>,
    pub(super) first: Option<(Was, Option<Excluded>)>,
    pub(super) then: Then,
    pub(super) keeps_the_line: bool,
    pub(super) keeps_its_own_line: bool,
}

impl fmt::Debug for Puts {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Folder => to.write_str("Folder"),
            Self::Text(text) => write!(to, "Text of {} bytes", text.len()),
            Self::Nothing => to.write_str("Nothing"),
        }
    }
}

impl Steps {
    pub(super) fn at(root: &Path, settings: &Path, shelf: Shelf) -> Self {
        Self {
            root: root.to_path_buf(),
            settings: settings.to_path_buf(),
            shelf,
            deeds: Vec::new(),
            of_the_copies: Vec::new(),
            first: None,
            then: Then::Keeps,
            keeps_the_line: false,
            keeps_its_own_line: false,
        }
    }

    pub fn told(&self) -> Vec<Step> {
        let first = self.of_the_copies.iter().flat_map(Steps::told);
        let own = self.deeds.iter().map(|deed| deed.step.clone());
        first.chain(own).collect()
    }

    pub fn does_to(&self, path: &Path) -> Option<Does> {
        self.told()
            .into_iter()
            .find(|step| step.path == path)
            .map(|step| step.does)
    }

    pub fn keeps_the_line_in_git(&self) -> bool {
        self.keeps_the_line
    }

    pub fn keeps_its_own_line_in_git(&self) -> bool {
        self.keeps_its_own_line
    }

    pub fn are_done(mut self) -> Result<(), BridgeError> {
        for of_a_copy in std::mem::take(&mut self.of_the_copies) {
            of_a_copy.are_done()?;
        }
        let stood = self
            .first
            .as_ref()
            .and_then(|_| self.shelf.holds(&self.root));
        if let Some((settings, excluded)) = &self.first {
            let kept = self.shelf.keeps(&self.root, settings.clone(), *excluded);
            kept.map_err(|error| BridgeError::Settings {
                path: self.settings.clone(),
                reason: format!("what stands there now could not be kept aside: {error}"),
            })?;
        }
        let mut done = Vec::new();
        for deed in &self.deeds {
            if let Err(error) = deed.is_done() {
                self.steps_back(&done, stood);
                return Err(error.into());
            }
            done.push(deed);
        }
        match self.then {
            Then::Keeps => {}
            Then::Notes(ref settings, excluded) => self.remembers(settings.clone(), excluded),
            Then::Forgets => self.shelf.forgets(&self.root),
        }
        Ok(())
    }

    fn remembers(&self, settings: Was, excluded: Option<Excluded>) {
        if let Err(error) = self.shelf.keeps(&self.root, settings, excluded) {
            tracing::warn!(%error, "what stood in the settings before Usta was not kept");
        }
    }

    fn steps_back(&self, done: &[&Deed], stood: Option<Before>) {
        let wrote = |deed: &&Deed| deed.step.path == self.settings;
        if self.first.is_none() || done.iter().any(wrote) {
            return;
        }
        for deed in done.iter().rev() {
            if matches!(deed.puts, Puts::Folder) {
                fs::remove_dir(&deed.step.path).ok();
            }
        }
        match stood {
            Some(stood) => self.remembers(stood.settings, stood.excluded),
            None => self.shelf.forgets(&self.root),
        }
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

    pub(super) fn makes_the_folder(&mut self, path: PathBuf) {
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
