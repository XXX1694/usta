use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::replace;
use serde::{Deserialize, Serialize};

use super::before::{Alone, Before, Excluded, Shelf, Was};
use super::trees::{self, EARLIER_STATES};
use crate::error::BridgeError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Does {
    Makes,
    Changes,
    Trims,
    GivesBack,
    Removes,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub path: PathBuf,
    pub does: Does,
}

enum Puts {
    Folder,
    Text(String),
    Nothing,
    NoStates(PathBuf),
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
pub(super) struct OfTheLine {
    pub excluded: Excluded,
    pub noted_at: Option<PathBuf>,
}

#[derive(Debug)]
pub struct Steps {
    root: PathBuf,
    settings: PathBuf,
    pub(super) shelf: Shelf,
    deeds: Vec<Deed>,
    line: Option<Deed>,
    states: Option<Deed>,
    pub(super) of_the_copies: Vec<Steps>,
    pub(super) not_its_copies: Vec<PathBuf>,
    pub(super) unread_copies: Vec<PathBuf>,
    pub(super) may_have_copies: bool,
    pub(super) keeps_states: bool,
    pub(super) holds_more: Option<(PathBuf, PathBuf)>,
    pub(super) first: Option<(Was, Option<Excluded>)>,
    pub(super) comes: Option<OfTheLine>,
    pub(super) goes: Option<OfTheLine>,
    pub(super) then: Then,
    pub(super) keeps_the_line: bool,
    pub(super) keeps_its_own_line: bool,
    pub(super) keeps_an_unmarked_line: bool,
}

impl fmt::Debug for Puts {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Folder => to.write_str("Folder"),
            Self::Text(text) => write!(to, "Text of {} bytes", text.len()),
            Self::Nothing => to.write_str("Nothing"),
            Self::NoStates(git) => write!(to, "No states in {}", git.display()),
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
            line: None,
            states: None,
            of_the_copies: Vec::new(),
            not_its_copies: Vec::new(),
            unread_copies: Vec::new(),
            may_have_copies: false,
            keeps_states: false,
            holds_more: None,
            first: None,
            comes: None,
            goes: None,
            then: Then::Keeps,
            keeps_the_line: false,
            keeps_its_own_line: false,
            keeps_an_unmarked_line: false,
        }
    }

    pub fn told(&self) -> Vec<Step> {
        let first = self.of_the_copies.iter().flat_map(Steps::told);
        let own = self.deeds.iter().chain(&self.line).chain(&self.states);
        first.chain(own.map(|deed| deed.step.clone())).collect()
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn copies(&self) -> impl Iterator<Item = &Path> {
        self.of_the_copies.iter().map(Steps::root)
    }

    pub fn stands_for(&self, projects: &[PathBuf]) -> usize {
        let left = self.of_the_copies.iter();
        let left = left.filter(|of_a_copy| !of_a_copy.told().is_empty());
        let (own, plain): (Vec<&Steps>, Vec<&Steps>) =
            left.partition(|of_a_copy| trees::is_one_of(&of_a_copy.root, projects));
        let unread = self
            .unread_copies
            .iter()
            .filter(|copy| trees::is_one_of(copy, projects))
            .count();
        let changes_its_own =
            !self.deeds.is_empty() || self.line.is_some() || self.states.is_some();
        usize::from(changes_its_own || !plain.is_empty()) + own.len() + unread
    }

    pub fn not_its_copies(&self) -> &[PathBuf] {
        &self.not_its_copies
    }

    pub fn unread_copies(&self) -> &[PathBuf] {
        &self.unread_copies
    }

    pub fn may_have_copies_nobody_finds(&self) -> bool {
        self.may_have_copies
    }

    pub fn keeps_earlier_states(&self) -> bool {
        self.keeps_states || self.of_the_copies.iter().any(Steps::keeps_earlier_states)
    }

    pub fn takes_earlier_states(&self) -> bool {
        self.states.is_some() || self.of_the_copies.iter().any(Steps::takes_earlier_states)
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

    pub fn keeps_an_unmarked_line_in_git(&self) -> bool {
        self.keeps_an_unmarked_line
    }

    pub fn are_done(self) -> Result<(), BridgeError> {
        let _alone = Alone::at(&trees::door_of(&self.root))?;
        self.does()
    }

    pub(super) fn does(mut self) -> Result<(), BridgeError> {
        let of_the_copies = std::mem::take(&mut self.of_the_copies);
        let left = of_the_copies.into_iter().map(Steps::does);
        let is_of_the_states = |error: &BridgeError| {
            matches!(
                error,
                BridgeError::StatesStay { .. } | BridgeError::HoldsMore { .. }
            )
        };
        let (kept_states, stayed): (Vec<BridgeError>, Vec<BridgeError>) =
            left.filter_map(Result::err).partition(is_of_the_states);
        let stayed = stayed.into_iter().next();
        if stayed.is_some() {
            self.lets_the_line_stay();
        }
        let stood = self.stood_before();
        self.keeps_what_stands()?;
        let mut done = Vec::new();
        for deed in self.deeds.iter().chain(&self.line) {
            if let Err(error) = deed.is_done() {
                self.steps_back(&done, stood);
                return Err(BridgeError::NotChanged {
                    path: deed.step.path.clone(),
                    reason: error.to_string(),
                });
            }
            done.push(deed);
        }
        match self.then {
            Then::Keeps => {}
            Then::Notes(ref settings, excluded) => self.remembers(settings.clone(), excluded),
            Then::Forgets => self.shelf.forgets(&self.root),
        }
        let noted_at = self.goes.as_ref().and_then(|line| line.noted_at.as_ref());
        if let Some(home) = noted_at.filter(|_| self.line.is_some()) {
            self.shelf.forgets_the_line(home);
        }
        let own_states = match &stayed {
            Some(_) => None,
            None => self.lets_the_states_go(),
        };
        let kept_states = own_states.or(kept_states.into_iter().next());
        stayed.or(kept_states).map_or(Ok(()), Err)
    }

    fn lets_the_states_go(&self) -> Option<BridgeError> {
        if let Some((path, stranger)) = self.holds_more.clone() {
            return Some(BridgeError::HoldsMore { path, stranger });
        }
        let deed = self.states.as_ref()?;
        let error = deed.is_done().err()?;
        let path = deed.step.path.clone();
        let told = error.get_ref();
        let found: Option<&ade_git::StatesStay> = told.and_then(|told| told.downcast_ref());
        Some(match found {
            Some(ade_git::StatesStay::HoldsMore(stranger)) => BridgeError::HoldsMore {
                path,
                stranger: stranger.clone(),
            },
            _ => BridgeError::StatesStay {
                path,
                reason: error.to_string(),
            },
        })
    }

    fn lets_the_line_stay(&mut self) {
        let Some(line) = self.goes.as_ref().filter(|_| self.line.take().is_some()) else {
            return;
        };
        self.keeps_the_line = true;
        self.keeps_its_own_line = true;
        if line.noted_at.is_none() && matches!(self.then, Then::Forgets) {
            self.then = Then::Notes(Was::Unknown, Some(line.excluded));
        }
    }

    fn stood_before(&self) -> Vec<(PathBuf, Option<Before>)> {
        let own = self.first.as_ref().map(|_| &self.root);
        let of_the_line = self.comes.as_ref().and_then(|line| line.noted_at.as_ref());
        let asked = own.into_iter().chain(of_the_line);
        asked
            .map(|root| (root.clone(), self.shelf.holds(root)))
            .collect()
    }

    fn keeps_what_stands(&self) -> Result<(), BridgeError> {
        let not_kept = |error: io::Error| BridgeError::NotKept {
            path: self.shelf.folder().to_path_buf(),
            reason: error.to_string(),
        };
        if let Some((settings, excluded)) = &self.first {
            let kept = self.shelf.keeps(&self.root, settings.clone(), *excluded);
            kept.map_err(not_kept)?;
        }
        let Some(line) = &self.comes else {
            return Ok(());
        };
        let Some(home) = &line.noted_at else {
            return Ok(());
        };
        let noted = self.shelf.notes_the_line(home, line.excluded);
        noted.map_err(not_kept)
    }

    fn remembers(&self, settings: Was, excluded: Option<Excluded>) {
        if let Err(error) = self.shelf.keeps(&self.root, settings, excluded) {
            tracing::warn!(kind = ?error.kind(), "what stood in the settings before Usta was not kept");
        }
        self.shelf.has_told(&self.root);
    }

    fn steps_back(&self, done: &[&Deed], stood: Vec<(PathBuf, Option<Before>)>) {
        let wrote = |deed: &&Deed| deed.step.path == self.settings;
        let noted_nothing = self.first.is_none() && self.comes.is_none();
        if noted_nothing || done.iter().any(wrote) {
            return;
        }
        for deed in done.iter().rev() {
            if matches!(deed.puts, Puts::Folder) {
                fs::remove_dir(&deed.step.path).ok();
            }
        }
        for (root, stood) in stood {
            match stood {
                Some(stood) => {
                    let kept = self.shelf.keeps(&root, stood.settings, stood.excluded);
                    if let Err(error) = kept {
                        tracing::warn!(kind = ?error.kind(), "what stood in the settings before Usta was not kept");
                    }
                }
                None => self.shelf.forgets(&root),
            }
        }
    }

    pub(super) fn puts(&mut self, path: PathBuf, text: String, does: Does) {
        let step = Step { path, does };
        let puts = Puts::Text(text);
        self.deeds.push(Deed { step, puts });
    }

    pub(super) fn lets_the_line_go(&mut self, path: PathBuf, left: Option<String>) {
        let (does, puts) = match left {
            Some(text) => (Does::Changes, Puts::Text(text)),
            None => (Does::Removes, Puts::Nothing),
        };
        let step = Step { path, does };
        self.line = Some(Deed { step, puts });
    }

    pub(super) fn takes(&mut self, path: PathBuf) {
        let does = Does::Removes;
        let step = Step { path, does };
        let puts = Puts::Nothing;
        self.deeds.push(Deed { step, puts });
    }

    pub(super) fn takes_the_states(&mut self, git: PathBuf) {
        let does = Does::Removes;
        let step = Step {
            path: git.join(EARLIER_STATES),
            does,
        };
        let puts = Puts::NoStates(git);
        self.states = Some(Deed { step, puts });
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
            Puts::NoStates(git) => ade_git::forgets_earlier_states(git).map_err(io::Error::other),
            Puts::Nothing => {
                let gone = match path.is_dir() {
                    true => fs::remove_dir(path),
                    false => fs::remove_file(path),
                };
                match gone {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                    gone => gone,
                }
            }
        }
    }
}
