use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::watch;

use super::clock::Clock;

pub const AFTER_A_TOUCH: Duration = Duration::from_secs(6);
pub const AFTER_TAKING_OVER: Duration = Duration::from_secs(60);
const WORTH_TELLING: Duration = Duration::from_millis(500);
const LOOK_AGAIN: Duration = Duration::from_millis(4);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holding {
    pub until: Option<Instant>,
    pub waiting: u32,
}

#[derive(Default)]
struct State {
    holding: Holding,
    touches: u64,
    finger_down: bool,
}

impl State {
    fn time_left(&self, now: Instant) -> Option<Duration> {
        let quiet = self.holding.until.map(|until| {
            let left = until.saturating_duration_since(now);
            if self.finger_down {
                left.max(AFTER_A_TOUCH)
            } else {
                left
            }
        });
        quiet.filter(|left| !left.is_zero())
    }
}

struct Shared {
    clock: Clock,
    state: Mutex<State>,
    freed: Condvar,
    told: watch::Sender<Holding>,
}

#[derive(Clone)]
pub struct Hold {
    shared: Arc<Shared>,
}

impl Hold {
    pub(super) fn by(clock: Clock) -> Self {
        Self {
            shared: Arc::new(Shared {
                clock,
                state: Mutex::default(),
                freed: Condvar::new(),
                told: watch::channel(Holding::default()).0,
            }),
        }
    }

    pub fn holding(&self) -> watch::Receiver<Holding> {
        self.shared.told.subscribe()
    }

    pub fn time_left(&self) -> Option<Duration> {
        self.state().time_left(self.shared.clock.now())
    }

    pub fn is_held(&self) -> bool {
        self.time_left().is_some()
    }

    pub fn touches(&self) -> u64 {
        self.state().touches
    }

    pub fn take_over(&self) {
        self.keep(AFTER_TAKING_OVER);
    }

    pub fn touched(&self) {
        self.state().touches += 1;
        self.keep(AFTER_A_TOUCH);
    }

    pub(super) fn finger(&self, down: bool) {
        let lifted = {
            let mut state = self.state();
            std::mem::replace(&mut state.finger_down, down) && !down
        };
        if lifted {
            self.keep(AFTER_A_TOUCH);
        }
    }

    pub fn give_back(&self) {
        let mut state = self.state();
        state.holding.until = None;
        state.finger_down = false;
        self.tell(&state);
        drop(state);
        self.shared.freed.notify_all();
    }

    pub fn wait_until_free(&self, most: Duration) -> bool {
        if !self.is_held() {
            return true;
        }
        let gives_up = self.shared.clock.now() + most;
        self.count_waiting(true);
        let mut state = self.state();
        let free = loop {
            let now = self.shared.clock.now();
            let Some(left) = state.time_left(now) else {
                break true;
            };
            if gives_up <= now {
                break false;
            }
            let pause = if self.shared.clock.is_by_hand() {
                LOOK_AGAIN
            } else {
                left.min(gives_up - now)
            };
            state = self
                .shared
                .freed
                .wait_timeout(state, pause)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        };
        drop(state);
        self.count_waiting(false);
        free
    }

    fn keep(&self, quiet: Duration) {
        let mut state = self.state();
        let until = self.shared.clock.now() + quiet;
        let known = state.holding.until;
        if known.is_none_or(|known| until > known) {
            state.holding.until = Some(until);
        }
        let told = self.shared.told.borrow().until;
        if told.is_none_or(|told| until > told + WORTH_TELLING) {
            self.tell(&state);
        }
    }

    fn count_waiting(&self, more: bool) {
        let mut state = self.state();
        let waiting = &mut state.holding.waiting;
        *waiting = if more {
            *waiting + 1
        } else {
            waiting.saturating_sub(1)
        };
        self.tell(&state);
    }

    fn tell(&self, state: &State) {
        self.shared.told.send_if_modified(|told| {
            let news = *told != state.holding;
            *told = state.holding;
            news
        });
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.shared
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    #[test]
    fn a_touch_holds_the_screen_until_it_has_been_quiet() {
        let clock = Clock::by_hand();
        let hold = Hold::by(clock.clone());
        assert!(!hold.is_held());
        hold.touched();
        clock.advance(AFTER_A_TOUCH / 2);
        hold.touched();
        clock.advance(AFTER_A_TOUCH - Duration::from_millis(1));
        assert!(hold.is_held(), "the second touch began the quiet time anew");
        clock.advance(Duration::from_millis(1));
        assert!(!hold.is_held());
        assert_eq!(hold.touches(), 2);
    }

    #[test]
    fn a_finger_that_rests_on_the_glass_keeps_the_screen() {
        let clock = Clock::by_hand();
        let hold = Hold::by(clock.clone());
        hold.finger(false);
        assert!(!hold.is_held(), "nothing was pressed");
        hold.finger(true);
        hold.touched();
        clock.advance(AFTER_A_TOUCH * 3);
        assert!(hold.is_held());
        hold.finger(false);
        clock.advance(AFTER_A_TOUCH - Duration::from_millis(1));
        assert!(hold.is_held(), "the quiet time begins with the lift");
        clock.advance(Duration::from_millis(1));
        assert!(!hold.is_held());
    }

    #[test]
    fn a_touch_does_not_shorten_a_screen_that_was_taken_over() {
        let clock = Clock::by_hand();
        let hold = Hold::by(clock.clone());
        hold.take_over();
        hold.touched();
        clock.advance(AFTER_A_TOUCH * 2);
        assert!(hold.is_held());
        hold.give_back();
        assert!(!hold.is_held());
    }

    #[test]
    fn who_waits_goes_on_as_soon_as_the_screen_is_given_back() {
        let hold = Hold::by(Clock::default());
        assert!(hold.wait_until_free(Duration::ZERO), "nobody holds it");
        hold.take_over();
        let started = Instant::now();
        assert!(!hold.wait_until_free(Duration::from_millis(20)));
        assert!(started.elapsed() >= Duration::from_millis(20));

        let waiting = hold.clone();
        let waited = thread::spawn(move || waiting.wait_until_free(Duration::from_secs(20)));
        while hold.holding().borrow().waiting == 0 {
            thread::sleep(Duration::from_millis(1));
        }
        hold.give_back();
        assert!(waited.join().is_ok_and(|free| free));
        assert_eq!(hold.holding().borrow().waiting, 0);
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}
