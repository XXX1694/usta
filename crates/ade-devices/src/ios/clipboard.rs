use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::DeviceError;
use crate::loans::{Loan, Loans};
use crate::program::Program;

use super::QUICK;

const READ_BY_THE_APP: Duration = Duration::from_millis(1500);

#[derive(Default)]
struct Kept {
    text: Option<String>,
    pastes: u64,
    due: Option<Instant>,
    loan: Option<Loan>,
}

impl Kept {
    fn take(&mut self) -> Option<String> {
        self.loan = None;
        self.due = None;
        self.text.take()
    }
}

#[derive(Default)]
struct Drawer {
    turn: Mutex<()>,
    kept: Mutex<Kept>,
}

fn locked<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Default)]
pub(super) struct Drawers {
    of: Arc<Mutex<HashMap<String, Arc<Drawer>>>>,
}

impl fmt::Debug for Drawers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Drawers")
    }
}

impl Drawers {
    fn of(&self, udid: &str) -> Arc<Drawer> {
        let mut drawers = locked(&self.of);
        Arc::clone(drawers.entry(udid.to_owned()).or_default())
    }

    pub(super) fn take(&self, udid: &str) -> Option<String> {
        locked(&self.of(udid).kept).take()
    }
}

#[derive(Clone)]
pub(super) struct Clipboard {
    simctl: Program,
    udid: String,
    drawer: Arc<Drawer>,
    loans: Loans,
}

impl Clipboard {
    pub(super) fn of(simctl: Program, udid: &str) -> Self {
        Self {
            simctl,
            udid: udid.to_owned(),
            drawer: Arc::default(),
            loans: Loans::default(),
        }
    }

    pub(super) fn kept_in(mut self, drawers: &Drawers, loans: &Loans) -> Self {
        self.drawer = drawers.of(&self.udid);
        self.loans = loans.clone();
        self
    }

    pub(super) fn paste(
        &self,
        text: &str,
        press: impl FnOnce() -> Result<(), DeviceError>,
    ) -> Result<(), DeviceError> {
        let _turn = locked(&self.drawer.turn);
        if locked(&self.drawer.kept).text.is_none() {
            let before = self.simctl.fed(&["pbpaste", &self.udid], "", QUICK)?;
            let quitting = self.clone();
            let loan = self.loans.lend(move || quitting.put_back_unwaited());
            let mut kept = locked(&self.drawer.kept);
            kept.text = Some(before);
            kept.loan = Some(loan);
        }
        if let Err(error) = self.put(text) {
            self.put_back();
            return Err(error);
        }
        let paste = {
            let mut kept = locked(&self.drawer.kept);
            kept.pastes += 1;
            kept.due = Some(Instant::now() + READ_BY_THE_APP);
            kept.pastes
        };
        let later = self.clone();
        thread::spawn(move || {
            thread::sleep(READ_BY_THE_APP);
            let _turn = locked(&later.drawer.turn);
            if locked(&later.drawer.kept).pastes == paste {
                later.put_back();
            }
        });
        press()
    }

    pub(super) fn settle(&self) {
        loop {
            let due = locked(&self.drawer.kept).due;
            let left = due.map(|due| due.saturating_duration_since(Instant::now()));
            match left {
                Some(left) if !left.is_zero() => thread::sleep(left),
                _ => break,
            }
        }
        let _turn = locked(&self.drawer.turn);
        self.put_back();
    }

    fn put_back(&self) {
        let kept = locked(&self.drawer.kept).take();
        let Some(text) = kept else {
            return;
        };
        if let Err(error) = self.put(&text) {
            tracing::warn!(%error, "the simulator's old clipboard could not be put back");
        }
    }

    fn put_back_unwaited(&self) {
        let kept = locked(&self.drawer.kept).take();
        let Some(text) = kept else {
            return;
        };
        if let Err(error) = self.simctl.fed_unwaited(&["pbcopy", &self.udid], &text) {
            tracing::warn!(%error, "the simulator's old clipboard could not be put back");
        }
    }

    fn put(&self, text: &str) -> Result<(), DeviceError> {
        self.simctl
            .fed(&["pbcopy", &self.udid], text, QUICK)
            .map(drop)
    }
}
