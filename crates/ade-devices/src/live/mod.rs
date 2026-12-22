mod bell;
mod clock;
mod feed;
mod hand;
mod hold;
mod keys;
mod memory;
mod picture;
mod place;
mod polled;
mod shape;
mod small;
mod wheel;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::watch;

pub use bell::Bell;
pub use clock::Clock;
pub use feed::Feed;
pub use hand::{Act, Button, Hand, Phase, Roll, Side, Touch, Wheel};
pub use hold::{AFTER_A_TOUCH, AFTER_TAKING_OVER, Hold, Holding};
pub use keys::{Key, Modifiers, Press};
pub use memory::Memory;
#[cfg(target_os = "macos")]
pub use picture::Surface;
pub use picture::{Picture, Pixels, Turn};
pub use place::{Area, Place};
pub use polled::polled;
pub use shape::{Bezel, Edge, Front, Shape, SideButton};

use crate::error::DeviceError;

pub const ENDED: &str = "The device was stopped.";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pace {
    #[default]
    Paused,
    Low,
    Full,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Starting(String),
    Live,
    Lost { why: String, retrying: bool },
    Closed(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grip {
    pub fingers: u8,
    pub hovers: bool,
    pub wheels: bool,
    pub types: bool,
    pub turns: bool,
    pub buttons: Vec<Button>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub name: String,
    pub not_the_best: Option<String>,
    pub better_after_a_restart: bool,
    pub grip: Grip,
}

impl Source {
    pub fn best(name: impl Into<String>, grip: Grip) -> Self {
        Self {
            name: name.into(),
            not_the_best: None,
            better_after_a_restart: false,
            grip,
        }
    }

    pub fn instead(name: impl Into<String>, why: impl Into<String>, grip: Grip) -> Self {
        Self {
            not_the_best: Some(why.into()),
            ..Self::best(name, grip)
        }
    }

    pub fn until_a_restart(self) -> Self {
        Self {
            better_after_a_restart: true,
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub state: State,
    pub source: Source,
    pub slow_until: Option<Instant>,
}

impl Status {
    pub fn time_slow(&self) -> Option<Duration> {
        let left = self.slow_until?.saturating_duration_since(Instant::now());
        (!left.is_zero()).then_some(left)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wish {
    pub pace: Pace,
    pub restarts: u32,
    pub closed: bool,
}

#[derive(Default)]
struct Watched {
    by_the_viewer: Pace,
    by_usta: u32,
}

struct Reins {
    feed: Feed,
    hand: Hand,
    watched: Mutex<Watched>,
}

pub struct Awake {
    reins: Arc<Reins>,
}

impl Drop for Awake {
    fn drop(&mut self) {
        self.reins
            .watch(|watched| watched.by_usta = watched.by_usta.saturating_sub(1));
    }
}

impl Reins {
    fn watch(&self, change: impl FnOnce(&mut Watched)) {
        let mut watched = self.watched.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut watched);
        let least = if watched.by_usta > 0 {
            Pace::Low
        } else {
            Pace::Paused
        };
        let pace = watched.by_the_viewer.max(least);
        self.feed.wish_for(|wish| wish.pace = pace);
    }

    fn let_go(&self) {
        self.hand.close();
        self.feed.wish_for(|wish| wish.closed = true);
        self.feed.say(State::Closed(ENDED.to_owned()));
    }
}

impl Drop for Reins {
    fn drop(&mut self) {
        self.let_go();
    }
}

#[derive(Clone)]
pub struct Live {
    model: Arc<str>,
    shape: Option<Arc<Shape>>,
    reins: Arc<Reins>,
}

impl Live {
    pub fn open(
        model: &str,
        source: Source,
        carry: impl FnMut(Act, &Feed) -> Result<(), DeviceError> + Send + 'static,
    ) -> (Self, Feed) {
        Self::open_by(Clock::default(), model, source, carry)
    }

    pub fn open_by(
        clock: Clock,
        model: &str,
        source: Source,
        carry: impl FnMut(Act, &Feed) -> Result<(), DeviceError> + Send + 'static,
    ) -> (Self, Feed) {
        let feed = Feed::new(source);
        let hand = Hand::over(feed.clone(), Hold::by(clock), carry);
        let live = Self {
            model: model.into(),
            shape: None,
            reins: Arc::new(Reins {
                feed: feed.clone(),
                hand,
                watched: Mutex::default(),
            }),
        };
        (live, feed)
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn shaped(mut self, shape: Shape) -> Self {
        self.shape = Some(Arc::new(shape));
        self
    }

    pub fn shape(&self) -> Option<&Shape> {
        self.shape.as_deref()
    }

    pub fn pictures(&self) -> watch::Receiver<Option<Arc<Picture>>> {
        self.reins.feed.pictures()
    }

    pub fn status(&self) -> watch::Receiver<Status> {
        self.reins.feed.status()
    }

    pub fn hand(&self) -> &Hand {
        &self.reins.hand
    }

    pub fn hold(&self) -> &Hold {
        self.reins.hand.hold()
    }

    pub fn pace(&self, pace: Pace) {
        self.reins.watch(|watched| watched.by_the_viewer = pace);
    }

    #[must_use]
    pub fn keep_awake(&self) -> Awake {
        self.reins.watch(|watched| watched.by_usta += 1);
        Awake {
            reins: Arc::clone(&self.reins),
        }
    }

    pub fn restart(&self) {
        self.reins.feed.wish_for(|wish| wish.restarts += 1);
    }

    pub fn close(&self) {
        self.reins.let_go();
    }
}
