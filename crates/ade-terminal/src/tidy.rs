use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use std::thread;
use std::time::Duration;

use alacritty_terminal::event::EventListener;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::Term;

use crate::screen;

const SETTLED_FOR: Duration = Duration::from_millis(400);
const ROWS_AT_ONCE: usize = 256;

#[derive(Default)]
pub(crate) struct Tidying {
    asked: AtomicU64,
    is_going: AtomicBool,
    is_owed: AtomicBool,
}

impl Tidying {
    pub(crate) fn ask<L: EventListener + Send + 'static>(
        self: &Arc<Self>,
        term: &Arc<FairMutex<Term<L>>>,
    ) {
        self.asked.fetch_add(1, Ordering::AcqRel);
        if self.is_going.swap(true, Ordering::AcqRel) {
            return;
        }
        let (this, term) = (Arc::clone(self), Arc::downgrade(term));
        let thread = thread::Builder::new().name("usta-terminal-tidy".to_owned());
        if thread.spawn(move || this.run(&term)).is_err() {
            self.is_going.store(false, Ordering::Release);
        }
    }

    pub(crate) fn takes_what_is_owed(&self) -> bool {
        self.is_owed.swap(false, Ordering::AcqRel)
    }

    fn run<L: EventListener>(&self, term: &Weak<FairMutex<Term<L>>>) {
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

    fn gives_back<L: EventListener>(&self, term: &Weak<FairMutex<Term<L>>>, asked: u64) {
        let mut done = Some(0);
        while let Some(from) = done
            && self.asked.load(Ordering::Acquire) == asked
            && let Some(term) = term.upgrade()
        {
            let mut term = term.lock();
            let is_hidden = screen::modes(&term).alt_screen;
            self.is_owed.store(is_hidden, Ordering::Release);
            if is_hidden {
                return;
            }
            done = screen::give_back_the_spare_room(&mut term, from, ROWS_AT_ONCE);
        }
    }
}
