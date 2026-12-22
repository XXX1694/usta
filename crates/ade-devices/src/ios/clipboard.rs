use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use crate::error::DeviceError;
use crate::program::Program;

use super::QUICK;

const READ_BY_THE_APP: Duration = Duration::from_millis(1500);

#[derive(Debug, Default)]
struct Kept {
    text: Option<String>,
    pastes: u64,
}

#[derive(Clone, Debug)]
pub(super) struct Clipboard {
    simctl: Program,
    udid: String,
    kept: Arc<Mutex<Kept>>,
}

impl Clipboard {
    pub(super) fn of(simctl: Program, udid: &str) -> Self {
        Self {
            simctl,
            udid: udid.to_owned(),
            kept: Arc::default(),
        }
    }

    pub(super) fn paste(
        &self,
        text: &str,
        press: impl FnOnce() -> Result<(), DeviceError>,
    ) -> Result<(), DeviceError> {
        let mut kept = self.kept();
        if kept.text.is_none() {
            kept.text = Some(self.simctl.fed(&["pbpaste", &self.udid], "", QUICK)?);
        }
        self.put(text)?;
        kept.pastes += 1;
        let paste = kept.pastes;
        let pressed = press();
        drop(kept);
        let later = self.clone();
        thread::spawn(move || {
            thread::sleep(READ_BY_THE_APP);
            later.put_back(paste);
        });
        pressed
    }

    fn put_back(&self, paste: u64) {
        let mut kept = self.kept();
        if kept.pastes != paste {
            return;
        }
        let Some(text) = kept.text.take() else {
            return;
        };
        if let Err(error) = self.put(&text) {
            tracing::warn!(%error, "the simulator's old clipboard could not be put back");
        }
    }

    fn put(&self, text: &str) -> Result<(), DeviceError> {
        self.simctl
            .fed(&["pbcopy", &self.udid], text, QUICK)
            .map(drop)
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
