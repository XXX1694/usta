use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use ade_core::{LidGuard, LidHold, MacNow};

mod mac;
#[cfg(test)]
pub(crate) mod tests;

pub use mac::{MacLid, NoLid};

const MARK: &str = "lid-held";
pub(crate) const LEFT_ALONE_AFTER: Duration = Duration::from_secs(5 * 60);

pub trait Lid: Send + 'static {
    fn mac(&self) -> MacNow;
    fn brings_sleep(&self) -> Option<bool>;
    fn is_told(&mut self, brings_sleep: bool) -> bool;
}

fn mark_in(data: &Path) -> PathBuf {
    data.join(MARK)
}

pub fn gives_the_lid_back(data: &Path, lid: &mut dyn Lid) -> bool {
    let mark = mark_in(data);
    if !mark.exists() {
        return false;
    }
    lid.is_told(true);
    let _ = fs::remove_file(mark);
    true
}

pub fn gives_back_a_lid_left_alone(data: &Path, lid: &mut dyn Lid, now: SystemTime) -> bool {
    let touched = fs::metadata(mark_in(data)).and_then(|mark| mark.modified());
    let is_left = touched.is_ok_and(|touched| {
        now.duration_since(touched)
            .is_ok_and(|alone| alone >= LEFT_ALONE_AFTER)
    });
    is_left && gives_the_lid_back(data, lid)
}

pub(crate) fn notes(lid: LidHold) {
    match lid {
        LidHold::Rests => tracing::info!("a closed lid brings sleep again"),
        LidHold::Holds => tracing::info!("a closed lid brings no sleep while agents work"),
        LidHold::HeldBack(LidGuard::Power) => {
            tracing::info!("on battery a closed lid brings sleep");
        }
        LidHold::HeldBack(LidGuard::Heat) => {
            tracing::info!("this Mac is hot, a closed lid brings sleep");
        }
        LidHold::Refused => tracing::warn!("macOS did not let the host hold a closed lid"),
    }
}

pub(crate) struct LidKeeper {
    lid: Box<dyn Lid>,
    mark: PathBuf,
    is_ours: bool,
}

impl LidKeeper {
    pub(crate) fn at(mut lid: Box<dyn Lid>, data: &Path) -> Self {
        gives_the_lid_back(data, lid.as_mut());
        Self {
            lid,
            mark: mark_in(data),
            is_ours: false,
        }
    }

    pub(crate) fn looks(&mut self, is_wanted: bool) -> LidHold {
        if !is_wanted {
            self.lets_go();
            return LidHold::Rests;
        }
        if let Some(guard) = LidGuard::holds_back(self.lid.mac()) {
            self.lets_go();
            return LidHold::HeldBack(guard);
        }
        self.holds()
    }

    fn holds(&mut self) -> LidHold {
        match self.lid.brings_sleep() {
            None => LidHold::Rests,
            Some(false) => {
                if self.is_ours {
                    self.marks();
                }
                LidHold::Holds
            }
            Some(true) => self.takes(),
        }
    }

    fn takes(&mut self) -> LidHold {
        if !self.marks() {
            self.is_ours = false;
            return LidHold::Refused;
        }
        let is_taken = self.lid.is_told(false) && self.lid.brings_sleep() == Some(false);
        if !is_taken {
            self.is_ours = true;
            self.lets_go();
            return LidHold::Refused;
        }
        self.is_ours = true;
        LidHold::Holds
    }

    fn marks(&self) -> bool {
        fs::write(&self.mark, std::process::id().to_string()).is_ok()
    }

    fn lets_go(&mut self) {
        if std::mem::take(&mut self.is_ours) {
            self.lid.is_told(true);
            let _ = fs::remove_file(&self.mark);
        }
    }
}

impl Drop for LidKeeper {
    fn drop(&mut self) {
        self.lets_go();
    }
}
