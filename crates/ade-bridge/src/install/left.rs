use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ade_project::safe::{private_folder, replace_as};
use serde::{Deserialize, Serialize};

use super::before::{Alone, ONLY_THE_PERSON, Shelf, known, place_in};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Out,
    BackIn,
}

#[derive(Serialize, Deserialize)]
struct Word {
    root: PathBuf,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    back_in: bool,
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

    fn notes(&self, root: &Path, said: Said) -> Result<(), BridgeError> {
        let word = Word {
            root: known(root),
            back_in: said == Said::BackIn,
        };
        let written = || {
            let text = serde_json::to_string(&word)?;
            private_folder(&self.folder)?;
            let place = place_in(&self.folder, root);
            replace_as(&place, text.as_bytes(), Some(ONLY_THE_PERSON))
        };
        written().map_err(|error: io::Error| BridgeError::NotKept {
            path: self.folder.clone(),
            reason: error.to_string(),
        })
    }

    fn forgets(&self, root: &Path) {
        let _ = fs::remove_file(place_in(&self.folder, root));
    }

    fn said_of(&self, root: &Path) -> Option<Said> {
        let text = fs::read_to_string(place_in(&self.folder, root)).ok()?;
        let word: Word = serde_json::from_str(&text).ok()?;
        (word.root == known(root)).then_some(match word.back_in {
            true => Said::BackIn,
            false => Said::Out,
        })
    }

    fn holds_a_word(&self) -> bool {
        self.folder.is_dir()
    }

    fn leads_out(&self, root: &Path) -> bool {
        led_by(root).is_some_and(|leader| self.said_of(&leader) == Some(Said::Out))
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

pub(crate) fn is_known_to_the_points(forwarder: &Forwarder) {
    let asked = Installer::over(forwarder.clone());
    let noted_in = Left::of(forwarder).folder;
    ade_git::keeps_no_points_where(&noted_in, move |folder| asked.was_taken_out_of(folder));
}

impl Installer {
    pub fn install(&self, root: &Path) -> Result<(), BridgeError> {
        self.install_told(root).map(drop)
    }

    pub fn install_told(&self, root: &Path) -> Result<Vec<Step>, BridgeError> {
        let _alone = Alone::at(&trees::door_of(root))?;
        let left = Left::of(&self.forwarder);
        let leader_is_out = left.holds_a_word() && left.leads_out(root);
        for place in spoken_for(root) {
            match leader_is_out {
                true => left.notes(&place, Said::BackIn)?,
                false => left.forgets(&place),
            }
        }
        let steps = self.would_install(root)?;
        let told = steps.told();
        steps.does()?;
        Shelf::of(&self.forwarder).owes_the_telling_of(root, &told);
        Ok(told)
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
            left.notes(&place, Said::Out)?;
        }
        let plan = self.would_remove_but(root, &[])?;
        let copies = plan
            .copies()
            .chain(plan.unread_copies().iter().map(PathBuf::as_path));
        for copy in copies.filter(|copy| left.said_of(copy) == Some(Said::BackIn)) {
            left.forgets(copy);
        }
        plan.does()
    }

    pub fn was_taken_out_of(&self, root: &Path) -> bool {
        let left = Left::of(&self.forwarder);
        if !left.holds_a_word() {
            return false;
        }
        match left.said_of(root) {
            Some(Said::Out) => true,
            Some(Said::BackIn) => false,
            None => left.leads_out(root),
        }
    }

    pub fn forgets_the_leave(&self, root: &Path) {
        let left = Left::of(&self.forwarder);
        for place in spoken_for(root) {
            left.forgets(&place);
        }
    }

    pub fn still_to_tell(&self, root: &Path) -> Vec<Step> {
        Shelf::of(&self.forwarder).still_to_tell(root)
    }

    pub fn has_told(&self, root: &Path) -> Result<(), BridgeError> {
        let _alone = Alone::at(&trees::door_of(root))?;
        Shelf::of(&self.forwarder).has_told(root);
        Ok(())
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
