use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvError, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{Flow, Lack, Piece};

use crate::docker::Docker;
use crate::place::Place;
use crate::seen::Seen;

const THREAD: &str = "usta-services";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    Seen(Arc<Seen>),
    Lacks { lack: Lack, opens_its_app: bool },
}

#[derive(Clone, Copy, Debug)]
pub struct Pace {
    pub together: Duration,
    pub without_events: Duration,
    pub until_docker_runs: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            together: Duration::from_millis(300),
            without_events: Duration::from_secs(10),
            until_docker_runs: Duration::from_secs(5),
        }
    }
}

enum Signal {
    Changed,
    Silent(u64),
    Leave,
}

#[derive(Debug)]
#[must_use]
pub struct Watch {
    signals: Sender<Signal>,
}

impl Watch {
    pub fn over(
        place: Place,
        pace: Pace,
        finds: impl Fn() -> Option<Docker> + Send + 'static,
        tells: impl FnMut(News) + Send + 'static,
    ) -> Self {
        let (signals, heard) = channel();
        let mut watcher = Watcher {
            place,
            pace,
            finds,
            tells,
            speaks: signals.clone(),
            heard,
            turn: 0,
        };
        let started = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || while watcher.goes_on() {});
        if let Err(error) = started {
            tracing::warn!(%error, "nobody watches the services");
        }
        Self { signals }
    }

    pub fn look_again(&self) {
        let _ = self.signals.send(Signal::Changed);
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.signals.send(Signal::Leave);
    }
}

struct Watcher<F, T> {
    place: Place,
    pace: Pace,
    finds: F,
    tells: T,
    speaks: Sender<Signal>,
    heard: Receiver<Signal>,
    turn: u64,
}

impl<F: Fn() -> Option<Docker>, T: FnMut(News)> Watcher<F, T> {
    fn goes_on(&mut self) -> bool {
        let Some(docker) = (self.finds)() else {
            return self.lacks(Lack::NoProgram, false);
        };
        self.turn += 1;
        let _changes = self.changes(&docker);
        loop {
            match docker.look(&self.place) {
                Ok(seen) => (self.tells)(News::Seen(Arc::new(seen))),
                Err(lack) => {
                    let opens = lack == Lack::NotRunning && docker.app_to_open().is_some();
                    return self.lacks(lack, opens);
                }
            }
            match self.hears() {
                Ok(Signal::Leave) | Err(_) => return false,
                Ok(Signal::Silent(_)) => return self.rests(self.pace.without_events),
                Ok(Signal::Changed) => {}
            }
            if !self.gathers() {
                return false;
            }
        }
    }

    fn hears(&self) -> Result<Signal, RecvError> {
        loop {
            match self.heard.recv() {
                Ok(Signal::Silent(turn)) if turn < self.turn => {}
                heard => return heard,
            }
        }
    }

    fn lacks(&mut self, lack: Lack, opens_its_app: bool) -> bool {
        (self.tells)(News::Lacks {
            lack,
            opens_its_app,
        });
        self.rests(self.pace.until_docker_runs)
    }

    fn changes(&self, docker: &Docker) -> Option<Flow> {
        let (speaks, turn) = (self.speaks.clone(), self.turn);
        let started = docker.changes(move |piece| {
            let _ = speaks.send(match piece {
                Piece::Said(_) => Signal::Changed,
                Piece::Ended(_) => Signal::Silent(turn),
            });
        });
        if let Err(error) = &started {
            tracing::debug!(%error, "docker does not tell of changes");
            let _ = self.speaks.send(Signal::Silent(turn));
        }
        started.ok()
    }

    fn gathers(&self) -> bool {
        let until = Instant::now() + self.pace.together;
        loop {
            match self.waits(until) {
                Err(RecvTimeoutError::Timeout) => return true,
                Ok(Signal::Leave) | Err(RecvTimeoutError::Disconnected) => return false,
                Ok(Signal::Silent(turn)) => {
                    let _ = self.speaks.send(Signal::Silent(turn));
                    return true;
                }
                Ok(Signal::Changed) => {}
            }
        }
    }

    fn rests(&self, patience: Duration) -> bool {
        let until = Instant::now() + patience;
        loop {
            match self.waits(until) {
                Ok(Signal::Changed) | Err(RecvTimeoutError::Timeout) => return true,
                Ok(Signal::Leave) | Err(RecvTimeoutError::Disconnected) => return false,
                Ok(Signal::Silent(_)) => {}
            }
        }
    }

    fn waits(&self, until: Instant) -> Result<Signal, RecvTimeoutError> {
        let left = until.saturating_duration_since(Instant::now());
        self.heard.recv_timeout(left)
    }
}
