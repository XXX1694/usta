mod bell;
mod clock;
mod cut;
mod doing;
mod feed;
mod hand;
mod hold;
mod keys;
mod likeness;
mod memory;
mod picture;
mod place;
mod polled;
mod quiet;
mod shape;
mod small;
mod view;
mod wheel;
mod whose;

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::watch;

pub use bell::Bell;
pub use clock::Clock;
pub use cut::Cut;
pub use doing::Handed;
pub use feed::Feed;
pub use hand::{Act, Button, Hand, Phase, Roll, Side, Touch, Wheel};
pub use hold::{AFTER_A_TOUCH, AFTER_TAKING_OVER, Hold, Holding};
pub use keys::{Key, Modifiers, Press};
pub(crate) use likeness::Likeness;
pub use memory::Memory;
#[cfg(target_os = "macos")]
pub use picture::Surface;
pub use picture::{Picture, Pixels, Turn};
pub use place::{Area, Place};
pub use polled::polled;
pub(crate) use polled::{StandIn, standing_in};
pub use quiet::{Attention, Calm, Rest};
pub use shape::{Bezel, Edge, Front, Shape, SideButton};

use crate::error::DeviceError;
pub use view::Awake;
use view::View;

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

#[derive(Clone)]
pub struct Live {
    likeness: Arc<Likeness>,
    view: Arc<View>,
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
        let likeness = Likeness::default();
        likeness.is(model, None);
        let live = Self {
            likeness: Arc::new(likeness),
            view: Arc::new(View::of(feed.clone(), hand)),
        };
        (live, feed)
    }

    #[must_use]
    pub fn guest(&self) -> Self {
        Self {
            view: Arc::new(self.view.guest()),
            ..self.clone()
        }
    }

    pub fn model(&self) -> &str {
        self.likeness.model()
    }

    pub fn shaped(self, shape: Shape) -> Self {
        self.likeness.is("", Some(shape));
        self
    }

    pub fn shape(&self) -> Option<&Shape> {
        self.likeness.shape()
    }

    pub(crate) fn feed(&self) -> &Feed {
        &self.view.reins.feed
    }

    pub(crate) fn likeness(&self) -> Arc<Likeness> {
        Arc::clone(&self.likeness)
    }

    pub fn pictures(&self) -> watch::Receiver<Option<Arc<Picture>>> {
        self.view.reins.feed.pictures()
    }

    pub fn status(&self) -> watch::Receiver<Status> {
        self.view.reins.feed.status()
    }

    pub fn hand(&self) -> &Hand {
        &self.view.reins.hand
    }

    pub fn hold(&self) -> &Hold {
        self.view.reins.hand.hold()
    }

    pub fn is_watched(&self) -> bool {
        self.view.reins.feed.wish().pace == Pace::Full
    }

    pub fn pace(&self, pace: Pace) {
        self.view.pace(pace);
    }

    #[must_use]
    pub fn keep_awake(&self) -> Awake {
        self.view.keep_awake()
    }

    pub fn restart(&self) {
        self.view.reins.feed.wish_for(|wish| wish.restarts += 1);
    }

    pub fn close(&self) {
        self.view.close();
    }
}
