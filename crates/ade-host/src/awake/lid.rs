use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use ade_core::{LidGuard, LidHold, MacNow};

use crate::parent::Worker;

mod mac;
#[cfg(test)]
pub(crate) mod tests;

pub use mac::{MacLid, NoLid};

const MARK: &str = "lid-held";
pub(crate) const LEFT_ALONE_AFTER: Duration = Duration::from_secs(5 * 60);

pub trait Lid: Send + 'static {
    fn has_a_lid(&self) -> bool;
    fn mac(&self) -> MacNow;
    fn is_told(&mut self, brings_sleep: bool) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    NothingWasHeld,
    StillKept,
    Back,
    LeftToMacos,
    NotTaken,
}

fn mark_in(folder: &Path) -> PathBuf {
    folder.join(MARK)
}

fn is_alone(lid: &dyn Lid) -> bool {
    LidGuard::Display.lets_through(lid.mac()) == Some(true)
}

pub fn gives_the_lid_back(folder: &Path, lid: &mut dyn Lid) -> Given {
    let mark = mark_in(folder);
    if !mark.exists() {
        return Given::NothingWasHeld;
    }
    if !lid.has_a_lid() || !is_alone(lid) {
        return Given::LeftToMacos;
    }
    if !lid.is_told(true) {
        return Given::NotTaken;
    }
    let _ = fs::remove_file(mark);
    Given::Back
}

pub fn gives_back_a_lid_left_alone(folder: &Path, lid: &mut dyn Lid, now: SystemTime) -> Given {
    let Ok(touched) = fs::metadata(mark_in(folder)).and_then(|mark| mark.modified()) else {
        return Given::NothingWasHeld;
    };
    let alone = now.duration_since(touched).unwrap_or_default();
    match alone >= LEFT_ALONE_AFTER {
        true => gives_the_lid_back(folder, lid),
        false => Given::StillKept,
    }
}

pub fn watches_the_lid(folder: &Path, lid: &mut dyn Lid, worker: Worker, now: SystemTime) -> Given {
    match worker {
        Worker::Ended => gives_the_lid_back(folder, lid),
        Worker::Lives => gives_back_a_lid_left_alone(folder, lid, now),
    }
}

pub(crate) fn notes(lid: LidHold) {
    match lid {
        LidHold::Rests => tracing::info!("a closed lid is left to macOS again"),
        LidHold::Holds => tracing::info!("a closed lid brings no sleep while agents work"),
        LidHold::HeldBack(LidGuard::Display) => {
            tracing::info!("another display is there, a closed lid is left to macOS");
        }
        LidHold::HeldBack(LidGuard::Power) => {
            tracing::info!("on battery a closed lid is left to macOS");
        }
        LidHold::HeldBack(LidGuard::Heat) => {
            tracing::info!("this Mac is hot, a closed lid is left to macOS");
        }
        LidHold::Unread(LidGuard::Display) => {
            tracing::warn!("the displays could not be read, a closed lid is left to macOS");
        }
        LidHold::Unread(LidGuard::Power) => {
            tracing::warn!("the power could not be read, a closed lid is left to macOS");
        }
        LidHold::Unread(LidGuard::Heat) => {
            tracing::warn!("the heat could not be read, a closed lid is left to macOS");
        }
        LidHold::Refused => tracing::warn!("macOS did not let the host hold a closed lid"),
        LidHold::NotGivenBack => {
            tracing::error!("macOS did not take a closed lid back, the host asks again");
        }
    }
}

pub(crate) struct LidKeeper {
    lid: Box<dyn Lid>,
    mark: PathBuf,
    is_ours: bool,
}

impl LidKeeper {
    pub(crate) fn at(lid: Box<dyn Lid>, folder: &Path) -> Self {
        let mark = mark_in(folder);
        Self {
            lid,
            is_ours: mark.exists(),
            mark,
        }
    }

    pub(crate) fn looks(&mut self, is_wanted: bool) -> LidHold {
        if !is_wanted && !self.is_ours {
            return LidHold::Rests;
        }
        if !self.lid.has_a_lid() {
            return LidHold::Rests;
        }
        let mac = self.lid.mac();
        let held_back = match is_wanted {
            true => LidGuard::holds_back(mac),
            false => Some(LidHold::Rests),
        };
        if LidGuard::Display.lets_through(mac) != Some(true) {
            return held_back.unwrap_or(LidHold::Unread(LidGuard::Display));
        }
        match held_back {
            Some(stands) if self.gives_back() => stands,
            Some(_) => LidHold::NotGivenBack,
            None => self.takes(),
        }
    }

    fn takes(&mut self) -> LidHold {
        if !self.marks() {
            return match self.gives_back() {
                true => LidHold::Refused,
                false => LidHold::NotGivenBack,
            };
        }
        if self.lid.is_told(false) {
            self.is_ours = true;
            return LidHold::Holds;
        }
        if !self.is_ours {
            let _ = fs::remove_file(&self.mark);
        }
        LidHold::Refused
    }

    fn marks(&self) -> bool {
        fs::write(&self.mark, std::process::id().to_string()).is_ok()
    }

    fn gives_back(&mut self) -> bool {
        if !self.is_ours {
            return true;
        }
        if !self.lid.is_told(true) {
            return false;
        }
        self.is_ours = false;
        let _ = fs::remove_file(&self.mark);
        true
    }
}

impl Drop for LidKeeper {
    fn drop(&mut self) {
        if self.lid.has_a_lid() && is_alone(self.lid.as_ref()) {
            self.gives_back();
        }
    }
}
