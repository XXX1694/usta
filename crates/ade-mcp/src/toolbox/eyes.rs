use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::live::{Attention, Calm, Live, Rest};

const OPEN_FOR: Duration = Duration::from_secs(20);
const THREAD: &str = "usta-eyes";

#[derive(Default)]
struct Seeing {
    attention: Option<Attention>,
    last: Option<Instant>,
}

#[derive(Clone, Default)]
pub(crate) struct Eyes(Arc<Mutex<Seeing>>);

impl Eyes {
    fn seeing(&self) -> MutexGuard<'_, Seeing> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn open(&self, live: &Live) {
        let mut seeing = self.seeing();
        seeing.last = Some(Instant::now());
        if let Some(attention) = &mut seeing.attention {
            attention.before_the_act();
            return;
        }
        let mut attention = live.attend();
        attention.before_the_act();
        seeing.attention = Some(attention);
        drop(seeing);
        let eyes = Arc::downgrade(&self.0);
        let closing = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || {
                let mut left = OPEN_FOR;
                while !left.is_zero() {
                    thread::sleep(left);
                    let Some(eyes) = eyes.upgrade().map(Eyes) else {
                        return;
                    };
                    left = eyes.close_when_tired();
                }
            });
        if let Err(error) = closing {
            tracing::warn!(%error, "a screen is watched until its device is let go");
        }
    }

    fn close_when_tired(&self) -> Duration {
        let mut seeing = self.seeing();
        let since = seeing.last.map_or(OPEN_FOR, |last| last.elapsed());
        let left = OPEN_FOR.saturating_sub(since);
        if left.is_zero() {
            seeing.attention = None;
        }
        left
    }

    pub(crate) fn close(&self) {
        self.seeing().attention = None;
    }

    pub(crate) fn until_quiet(&self, calm: Calm) -> Rest {
        let mut seeing = self.seeing();
        let rest = seeing
            .attention
            .as_mut()
            .map_or(Rest::Blind, |attention| attention.until_quiet(calm));
        seeing.last = Some(Instant::now());
        rest
    }

    pub(crate) fn stirs_within(&self, patience: Duration) -> bool {
        let mut seeing = self.seeing();
        let attention = seeing.attention.as_mut();
        attention.is_some_and(|attention| attention.stirs_within(patience))
    }

    pub(crate) fn has_stirred(&self) -> bool {
        let mut seeing = self.seeing();
        seeing
            .attention
            .as_mut()
            .is_some_and(Attention::has_stirred)
    }
}
