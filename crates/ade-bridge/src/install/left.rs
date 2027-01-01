use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::{private_folder, replace_as};
use serde::{Deserialize, Serialize};

use super::before::{Alone, ONLY_THE_PERSON, known, place_in};
use super::steps::Step;
use super::trees::{self, Trees};
use super::{Health, Installer};
use crate::error::BridgeError;
use crate::forwarder::Forwarder;

const FOLDER: &str = "left";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unasked {
    Stands,
    StaysOut,
}

#[derive(Serialize, Deserialize)]
struct Word {
    root: PathBuf,
}

struct Left {
    folder: PathBuf,
}

impl Left {
    fn of(forwarder: &Forwarder) -> Self {
        Self {
            folder: forwarder.endpoint.with_file_name(FOLDER),
        }
    }

    fn notes(&self, root: &Path) -> io::Result<()> {
        let word = Word { root: known(root) };
        let text = serde_json::to_string(&word)?;
        private_folder(&self.folder)?;
        let place = place_in(&self.folder, root);
        replace_as(&place, text.as_bytes(), Some(ONLY_THE_PERSON))
    }

    fn forgets(&self, root: &Path) {
        let _ = fs::remove_file(place_in(&self.folder, root));
    }

    fn holds(&self, root: &Path) -> bool {
        let text = fs::read_to_string(place_in(&self.folder, root));
        let word = text.ok().and_then(|text| serde_json::from_str(&text).ok());
        word.is_some_and(|word: Word| word.root == known(root))
    }
}

fn spoken_for(root: &Path) -> Vec<PathBuf> {
    let apart = Trees::of(root)
        .filter(|trees| trees.leads && trees.home != root)
        .map(|trees| trees.home);
    std::iter::once(root.to_path_buf()).chain(apart).collect()
}

fn led_by(root: &Path) -> Option<PathBuf> {
    let trees = Trees::of(root).filter(|trees| !trees.leads)?;
    trees.main.clone().or_else(|| trees.noted_apart_from(root))
}

impl Installer {
    pub fn install(&self, root: &Path) -> Result<(), BridgeError> {
        self.install_told(root).map(drop)
    }

    pub fn install_told(&self, root: &Path) -> Result<Vec<Step>, BridgeError> {
        let _alone = Alone::at(&trees::door_of(root))?;
        let left = Left::of(&self.forwarder);
        for place in spoken_for(root) {
            left.forgets(&place);
        }
        let steps = self.would_install(root)?;
        let told = steps.told();
        steps.does().map(|()| told)
    }

    pub fn installs_unasked(&self, root: &Path) -> Result<Unasked, BridgeError> {
        let _alone = Alone::at(&trees::door_of(root))?;
        if self.was_taken_out_of(root) {
            return Ok(Unasked::StaysOut);
        }
        self.would_install(root)?.does().map(|()| Unasked::Stands)
    }

    pub fn goes_out_of(&self, root: &Path) -> Result<(), BridgeError> {
        let _alone = Alone::at(&trees::door_of(root))?;
        let left = Left::of(&self.forwarder);
        for place in spoken_for(root) {
            left.notes(&place).map_err(|error| BridgeError::NotKept {
                path: left.folder.clone(),
                reason: error.to_string(),
            })?;
        }
        self.would_remove_but(root, &[])?.does()
    }

    pub fn was_taken_out_of(&self, root: &Path) -> bool {
        let left = Left::of(&self.forwarder);
        left.holds(root) || led_by(root).is_some_and(|leader| left.holds(&leader))
    }

    pub fn forgets_the_leave(&self, root: &Path) {
        let left = Left::of(&self.forwarder);
        for place in spoken_for(root) {
            left.forgets(&place);
        }
    }

    pub fn mends(&self, root: &Path) -> Result<Health, BridgeError> {
        let found = self.health(root);
        let is_to_mend = matches!(found, Health::Missing | Health::Outdated);
        if !is_to_mend || !root.is_dir() {
            return Ok(found);
        }
        self.installs_unasked(root)?;
        Ok(self.health(root))
    }
}
