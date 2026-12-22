use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{best, carrier, is_starting, played, tried, why_there_are_screenshots};
use crate::android::avd::Avd;
use crate::android::door::{Door, Shut};
use crate::android::link::Link;
use crate::live::{Likeness, Pace, StandIn, State, Turn};

const PATIENCE: Duration = Duration::from_secs(20);
const WHILE_STARTING: Duration = Duration::from_secs(3);
const AFTERWARDS: [Duration; 4] = [
    Duration::from_secs(1),
    Duration::from_secs(3),
    Duration::from_secs(8),
    Duration::from_secs(15),
];
const RARELY: Duration = Duration::from_secs(30);
const ASLEEP: Duration = Duration::from_secs(3600);
const GONE: &str = "The emulator has closed.";

pub(super) struct Again {
    pub(super) link: Link,
    pub(super) stand_in: StandIn,
    pub(super) likeness: Arc<Likeness>,
}

struct Opened {
    door: Door,
    held: Turn,
    avd: Avd,
}

impl Again {
    pub(super) fn run(self) {
        let mut tries = 0;
        let mut was_starting = false;
        let mut pause = WHILE_STARTING;
        while self.rests(pause) {
            let is_starting = is_starting(&self.link);
            if was_starting && !is_starting {
                tries = 0;
            }
            was_starting = is_starting;
            let shut = match self.opened() {
                Ok(opened) => return self.hands_over(opened),
                Err(shut) => shut,
            };
            if self.is_over() {
                return;
            }
            self.stand_in
                .says(&why_there_are_screenshots(&shut, is_starting));
            if shut.is_for_good && !is_starting {
                return;
            }
            pause = if is_starting {
                WHILE_STARTING
            } else {
                AFTERWARDS.get(tries).copied().unwrap_or(RARELY)
            };
            tries += 1;
        }
    }

    fn is_over(&self) -> bool {
        let feed = self.stand_in.feed();
        feed.wish().closed || feed.is_over()
    }

    fn rests(&self, pause: Duration) -> bool {
        let feed = self.stand_in.feed();
        let due = Instant::now() + pause;
        loop {
            let wish = feed.wish();
            if self.is_over() {
                return false;
            }
            let left = due.saturating_duration_since(Instant::now());
            if wish.pace == Pace::Paused {
                feed.rest(wish, ASLEEP);
            } else if left.is_zero() {
                return true;
            } else {
                feed.rest(wish, left);
            }
        }
    }

    fn opened(&self) -> Result<Opened, Shut> {
        let door = Door::of(&self.link)?;
        if !door.is_there() {
            self.stand_in.feed().say(State::Closed(GONE.to_owned()));
        }
        let held = tried(&door, PATIENCE)?;
        let avd = Avd::behind(&door, &self.link);
        Ok(Opened { door, held, avd })
    }

    fn hands_over(self, Opened { door, held, avd }: Opened) {
        tracing::info!(serial = self.link.serial(), "the live stream has come");
        self.likeness.is(&avd.model, avd.shape.clone());
        let (carrier, heard) = carrier(&self.link, &avd);
        let feed = self.stand_in.feed().clone();
        self.stand_in
            .is_relieved_by(best(), move |act, _| carrier.carry(act));
        drop(self);
        played(door, held, &avd, feed, heard);
    }
}
