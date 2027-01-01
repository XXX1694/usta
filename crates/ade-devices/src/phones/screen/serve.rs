use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use super::shot::Shot;
use super::wire::{Asked, Told};
use crate::live::Pace;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Access {
    Allowed,
    Asks,
    Refused,
}

pub(super) trait Camera {
    fn access(&mut self) -> Access;

    fn finds(&mut self) -> bool;

    fn sees(&self) -> String;

    fn starts(&mut self) -> Result<(), String>;

    fn is_here(&self) -> bool;

    fn newest(&mut self) -> Option<Shot>;

    fn rests(&mut self);
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rates {
    pub full: Duration,
    pub low: Duration,
    pub looks: Duration,
    pub patience: Duration,
}

impl Default for Rates {
    fn default() -> Self {
        Self {
            full: Duration::from_millis(125),
            low: Duration::from_secs(1),
            looks: Duration::from_millis(250),
            patience: Duration::from_secs(8),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stand {
    AtTheDoor { has_told: bool },
    Seeking { since: Instant, has_told: bool },
    Shooting { since: Instant, has_told: bool },
}

const OUTSIDE: Stand = Stand::AtTheDoor { has_told: false };

struct Server<'a, C, W> {
    camera: &'a mut C,
    out: W,
    rates: Rates,
    pace: Pace,
    stand: Stand,
    last: Option<Shot>,
    due: Instant,
}

pub(super) fn serve<C: Camera>(
    camera: &mut C,
    asked: &Receiver<Asked>,
    out: impl Write,
    rates: Rates,
) -> io::Result<()> {
    let mut server = Server {
        camera,
        out,
        rates,
        pace: Pace::Paused,
        stand: OUTSIDE,
        last: None,
        due: Instant::now(),
    };
    let served = server.runs(asked);
    server.camera.rests();
    served
}

pub(super) fn hears(mut from: impl Read, tell: &Sender<Asked>) {
    while let Ok(asked) = Asked::read(&mut from) {
        if asked.is_some_and(|asked| tell.send(asked).is_err()) {
            return;
        }
    }
}

impl<C: Camera, W: Write> Server<'_, C, W> {
    fn runs(&mut self, asked: &Receiver<Asked>) -> io::Result<()> {
        loop {
            let heard = match self.pace {
                Pace::Paused => asked.recv().map_err(|_| RecvTimeoutError::Disconnected),
                _ => asked.recv_timeout(self.due.saturating_duration_since(Instant::now())),
            };
            let again = match heard {
                Ok(Asked::Pace(pace)) => {
                    self.goes_at(pace);
                    false
                }
                Ok(Asked::Again) => true,
                Err(RecvTimeoutError::Timeout) => false,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            };
            if self.pace == Pace::Paused {
                continue;
            }
            if (again || Instant::now() >= self.due) && !self.steps(again)? {
                return Ok(());
            }
        }
    }

    fn goes_at(&mut self, pace: Pace) {
        self.pace = pace;
        self.due = Instant::now();
        if pace == Pace::Paused {
            self.camera.rests();
            self.stand = OUTSIDE;
            self.last = None;
        }
    }

    fn says(&mut self, told: &Told) -> io::Result<()> {
        told.write(&mut self.out)
    }

    fn seeks(&mut self, has_told: bool) {
        let since = Instant::now();
        self.stand = Stand::Seeking { since, has_told };
    }

    fn steps(&mut self, again: bool) -> io::Result<bool> {
        let goes_on = match self.stand {
            Stand::AtTheDoor { has_told } => self.at_the_door(has_told)?,
            Stand::Seeking { since, has_told } => self.seeking(since, has_told)?,
            Stand::Shooting { since, has_told } => self.shooting(since, has_told, again)?,
        };
        let pause = match self.pace {
            _ if self.last.is_none() => self.rates.looks,
            Pace::Full => self.rates.full,
            Pace::Low | Pace::Paused => self.rates.low,
        };
        self.due = Instant::now() + pause;
        Ok(goes_on)
    }

    fn at_the_door(&mut self, has_told: bool) -> io::Result<bool> {
        match self.camera.access() {
            Access::Allowed => {
                self.says(&Told::Seeks)?;
                self.seeks(false);
                self.seeking(Instant::now(), false)
            }
            Access::Asks => {
                if !has_told {
                    self.says(&Told::Asks)?;
                    self.stand = Stand::AtTheDoor { has_told: true };
                }
                Ok(true)
            }
            Access::Refused => {
                self.says(&Told::Refused)?;
                Ok(false)
            }
        }
    }

    fn seeking(&mut self, since: Instant, has_told: bool) -> io::Result<bool> {
        if self.camera.finds() {
            if let Err(why) = self.camera.starts() {
                self.says(&Told::Broken(why))?;
                return Ok(false);
            }
            self.last = None;
            self.stand = Stand::Shooting {
                since: Instant::now(),
                has_told: false,
            };
        } else if !has_told && since.elapsed() >= self.rates.patience {
            let seen = self.camera.sees();
            self.says(&Told::Note(seen))?;
            self.says(&Told::Unseen)?;
            self.stand = Stand::Seeking {
                since,
                has_told: true,
            };
        }
        Ok(true)
    }

    fn shooting(&mut self, since: Instant, has_told: bool, again: bool) -> io::Result<bool> {
        if !self.camera.is_here() {
            self.camera.rests();
            self.last = None;
            self.says(&Told::Unseen)?;
            self.seeks(true);
            return Ok(true);
        }
        let newest = self.camera.newest();
        let is_news = |shot: &Shot| self.last.as_ref().is_none_or(|last| !last.is_like(shot));
        let fresh = newest.filter(|shot| again || is_news(shot));
        let wanted = fresh.or_else(|| self.last.as_ref().filter(|_| again).map(Shot::share));
        if let Some(shot) = wanted {
            self.last = Some(shot.share());
            self.says(&Told::Shot(shot))?;
        } else if self.last.is_none() && !has_told && since.elapsed() >= self.rates.patience {
            self.says(&Told::Dark)?;
            self.stand = Stand::Shooting {
                since,
                has_told: true,
            };
        }
        Ok(true)
    }
}
