use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Waker};
use std::thread;
use std::time::{Duration, Instant};

use tokio::sync::watch;

use super::bell::Bell;
use super::picture::{Picture, Pixels};
use super::{Live, Pace, State};
use crate::frame::Frame;

const LONGEST: u32 = 96;
const WEAK: u8 = 8;
const STRONG: u8 = 16;
const STRONG_CELLS: usize = 8;
const SCROLL_BAR: usize = 2;
const WORTH_A_LOOK_INSIDE: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Calm {
    pub react: Duration,
    pub quiet: Duration,
    pub most: Duration,
    pub doubt: Duration,
}

impl Calm {
    #[must_use]
    pub fn what_is_left_after(self, passed: Duration) -> Self {
        Self {
            react: self.react.saturating_sub(passed),
            doubt: self.doubt.saturating_sub(passed),
            ..self
        }
    }

    pub fn when_nothing_was_done() -> Self {
        Self {
            react: Duration::from_millis(150),
            doubt: Duration::ZERO,
            ..Self::default()
        }
    }

    pub fn after_typing() -> Self {
        Self {
            react: Duration::from_millis(150),
            doubt: Duration::from_millis(400),
            ..Self::default()
        }
    }
}

impl Default for Calm {
    fn default() -> Self {
        Self {
            react: Duration::from_millis(250),
            quiet: Duration::from_millis(150),
            most: Duration::from_millis(1500),
            doubt: Duration::from_millis(900),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Quiet { moved: bool },
    Moving,
    Blind,
}

struct Sketch {
    size: (u32, u32),
    across: usize,
    cells: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Change {
    None,
    Weak,
    Strong,
}

pub struct Attention {
    view: Live,
    pictures: watch::Receiver<Option<Arc<Picture>>>,
    sketch: Option<Sketch>,
    number: u64,
    frame: Option<Arc<Frame>>,
    bell: Arc<Bell>,
}

impl Live {
    #[must_use]
    pub fn attend(&self) -> Attention {
        let view = self.guest();
        view.pace(Pace::Full);
        Attention {
            pictures: view.pictures(),
            view,
            sketch: None,
            number: 0,
            frame: None,
            bell: Arc::default(),
        }
    }
}

fn frame_of(picture: &Picture) -> Option<Arc<Frame>> {
    match &picture.pixels {
        Pixels::Encoded(frame) => Some(Arc::clone(frame)),
        _ => None,
    }
}

impl Sketch {
    fn of(picture: &Picture) -> Option<Self> {
        let small = picture.small(LONGEST)?;
        let grey = |pixel: &image::Rgb<u8>| {
            let [red, green, blue] = pixel.0.map(u32::from);
            ((red * 3 + green * 6 + blue) / 10) as u8
        };
        Some(Self {
            size: picture.size,
            across: small.width() as usize,
            cells: small.pixels().map(grey).collect(),
        })
    }

    fn change_to(&self, newer: &Sketch) -> Change {
        if self.size != newer.size {
            let turned = self.cells.len() == newer.cells.len() && self.size.0 == newer.size.1;
            return if turned { Change::Strong } else { Change::None };
        }
        let content = SCROLL_BAR..self.across.saturating_sub(SCROLL_BAR);
        let differ = |least: u8| {
            let pairs = self.cells.iter().zip(&newer.cells).enumerate();
            let content = content.clone();
            pairs.filter(move |(at, (one, other))| {
                one.abs_diff(**other) > least && content.contains(&(at % self.across))
            })
        };
        if differ(STRONG).nth(STRONG_CELLS - 1).is_some() {
            Change::Strong
        } else if differ(WEAK).next().is_some() {
            Change::Weak
        } else {
            Change::None
        }
    }
}

impl Attention {
    pub fn rests(&self) {
        self.view.pace(Pace::Paused);
    }

    pub fn wakes(&self) {
        self.view.pace(Pace::Full);
    }

    pub fn sees(&self) -> bool {
        self.view.status().borrow().state == State::Live && self.pictures.borrow().is_some()
    }

    pub fn before_the_act(&mut self) {
        self.wakes();
        let newest = self.pictures.borrow_and_update().clone();
        self.number = newest.as_ref().map_or(0, |picture| picture.number);
        self.frame = newest.as_deref().and_then(frame_of);
        self.sketch = newest
            .filter(|_| self.frame.is_none())
            .and_then(|picture| Sketch::of(&picture));
    }

    fn change(&mut self, looks_inside: bool) -> Change {
        let newest = self.pictures.borrow_and_update().clone();
        let Some(picture) = newest.filter(|picture| picture.number != self.number) else {
            return Change::None;
        };
        self.number = picture.number;
        let frame = frame_of(&picture);
        let known = std::mem::replace(&mut self.frame, frame.clone());
        if let Some(frame) = frame {
            if known.is_some_and(|known| known.bytes == frame.bytes) {
                return Change::None;
            }
            if !looks_inside {
                return Change::Strong;
            }
        }
        let Some(newer) = Sketch::of(&picture) else {
            return Change::Weak;
        };
        let change = self
            .sketch
            .as_ref()
            .map_or(Change::Weak, |known| known.change_to(&newer));
        self.sketch = Some(newer);
        change
    }

    fn next_picture(&mut self, until: Instant) {
        let waker = Waker::from(Arc::clone(&self.bell));
        let mut changed = pin!(self.pictures.changed());
        let mut context = Context::from_waker(&waker);
        if changed.as_mut().poll(&mut context).is_pending() {
            self.bell
                .wait_at_most(until.saturating_duration_since(Instant::now()));
        }
    }

    pub fn stirs_within(&mut self, patience: Duration) -> bool {
        let until = Instant::now() + patience;
        while Instant::now() < until {
            if self.has_stirred() {
                return true;
            }
            self.next_picture(until);
        }
        false
    }

    pub fn has_stirred(&mut self) -> bool {
        self.change(false) == Change::Strong
    }

    pub fn until_it_reacts(&mut self, least: Duration, most: Duration) {
        let begun = Instant::now();
        while begun.elapsed() < most && self.change(false) == Change::None {
            self.next_picture(begun + most);
        }
        thread::sleep(least.saturating_sub(begun.elapsed()));
    }

    pub fn until_quiet(&mut self, calm: Calm) -> Rest {
        if !self.sees() {
            return Rest::Blind;
        }
        let begun = Instant::now();
        let (mut stirred, mut moved) = (begun, false);
        loop {
            let looks_inside = begun.elapsed() > WORTH_A_LOOK_INSIDE;
            match self.change(looks_inside) {
                Change::Strong => {
                    stirred = Instant::now();
                    moved = true;
                }
                Change::Weak | Change::None => {}
            }
            let patience = if moved { calm.quiet } else { calm.react };
            let calm_at = stirred + patience;
            let now = Instant::now();
            if calm_at <= now {
                return Rest::Quiet { moved };
            }
            if begun + calm.most <= now {
                return Rest::Moving;
            }
            self.next_picture(calm_at.min(begun + calm.most));
        }
    }
}
