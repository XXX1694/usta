use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::feed::Feed;
use super::hand::Hand;
use super::{ENDED, Pace, State};

const OWNER: u64 = 0;

pub(super) struct Reins {
    pub(super) feed: Feed,
    pub(super) hand: Hand,
    guests: AtomicU64,
    paces: Mutex<BTreeMap<u64, Pace>>,
}

impl Reins {
    fn let_go(&self) {
        self.hand.close();
        self.feed.wish_for(|wish| wish.closed = true);
        self.feed.say(State::Closed(ENDED.to_owned()));
    }

    fn keep(&self, view: u64, pace: Option<Pace>) {
        let mut paces = self.paces.lock().unwrap_or_else(PoisonError::into_inner);
        match pace {
            Some(pace) => paces.insert(view, pace),
            None => paces.remove(&view),
        };
        let fastest = paces.values().copied().max_by_key(|pace| match pace {
            Pace::Paused => 0,
            Pace::Low => 1,
            Pace::Full => 2,
        });
        self.feed
            .wish_for(|wish| wish.pace = fastest.unwrap_or_default());
    }
}

impl Drop for Reins {
    fn drop(&mut self) {
        self.let_go();
    }
}

pub(super) struct View {
    pub(super) reins: Arc<Reins>,
    number: u64,
    has_left: Mutex<bool>,
}

impl View {
    pub(super) fn of(feed: Feed, hand: Hand) -> Self {
        Self::numbered(
            Arc::new(Reins {
                feed,
                hand,
                guests: AtomicU64::new(OWNER),
                paces: Mutex::default(),
            }),
            OWNER,
        )
    }

    fn numbered(reins: Arc<Reins>, number: u64) -> Self {
        Self {
            reins,
            number,
            has_left: Mutex::new(false),
        }
    }

    pub(super) fn guest(&self) -> Self {
        let number = self.reins.guests.fetch_add(1, Ordering::Relaxed) + 1;
        Self::numbered(Arc::clone(&self.reins), number)
    }

    pub(super) fn pace(&self, pace: Pace) {
        let has_left = self.has_left.lock().unwrap_or_else(PoisonError::into_inner);
        if !*has_left {
            self.reins.keep(self.number, Some(pace));
        }
    }

    pub(super) fn close(&self) {
        self.leave();
        if self.number == OWNER {
            self.reins.let_go();
        }
    }

    fn leave(&self) {
        let mut has_left = self.has_left.lock().unwrap_or_else(PoisonError::into_inner);
        *has_left = true;
        self.reins.keep(self.number, None);
    }
}

impl Drop for View {
    fn drop(&mut self) {
        self.leave();
    }
}
