use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use alacritty_terminal::event::EventListener;

use crate::screen;
use crate::turn::{InTurn, Later};

const SETTLED_FOR: Duration = Duration::from_millis(400);
const ROWS_AT_ONCE: usize = 256;

#[derive(Default)]
pub(crate) struct Tidying {
    asked: AtomicU64,
    is_going: AtomicBool,
    is_owed: AtomicBool,
}

impl Tidying {
    pub(crate) fn ask<L: EventListener + Send + 'static>(self: &Arc<Self>, term: &InTurn<L>) {
        self.asked.fetch_add(1, Ordering::AcqRel);
        if self.is_going.swap(true, Ordering::AcqRel) {
            return;
        }
        let (this, term) = (Arc::clone(self), term.later());
        let thread = thread::Builder::new().name("usta-terminal-tidy".to_owned());
        if thread.spawn(move || this.run(&term)).is_err() {
            self.is_going.store(false, Ordering::Release);
        }
    }

    pub(crate) fn takes_what_is_owed(&self) -> bool {
        self.is_owed.swap(false, Ordering::AcqRel)
    }

    fn run<L: EventListener>(&self, term: &Later<L>) {
        loop {
            let asked = self.once_it_settles();
            self.gives_back(term, asked);
            self.is_going.store(false, Ordering::Release);
            let is_done = self.asked.load(Ordering::Acquire) == asked;
            if is_done || self.is_going.swap(true, Ordering::AcqRel) {
                return;
            }
        }
    }

    fn once_it_settles(&self) -> u64 {
        let mut asked = self.asked.load(Ordering::Acquire);
        loop {
            thread::sleep(SETTLED_FOR);
            let now = self.asked.load(Ordering::Acquire);
            if now == asked {
                return asked;
            }
            asked = now;
        }
    }

    fn gives_back<L: EventListener>(&self, term: &Later<L>, asked: u64) {
        let mut done = Some(0);
        while let Some(from) = done
            && self.asked.load(Ordering::Acquire) == asked
            && let Some(term) = term.still_there()
        {
            let gave = term.with(|term| {
                let is_hidden = screen::modes(term).alt_screen;
                self.is_owed.store(is_hidden, Ordering::Release);
                (!is_hidden).then(|| screen::give_back_the_spare_room(term, from, ROWS_AT_ONCE))
            });
            let Some(next) = gave else {
                return;
            };
            done = next;
        }
    }
}
