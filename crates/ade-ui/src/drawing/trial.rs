use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

const ROOM_OF_THE_HAND: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slow {
    TookTooLong,
    Held,
    Fell,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bench {
    Free,
    Taken,
    Held,
}

#[derive(Clone)]
pub(super) struct Trial {
    turn: Arc<Mutex<()>>,
    bench: Arc<Mutex<Bench>>,
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            turn: Arc::default(),
            bench: Arc::new(Mutex::new(Bench::Free)),
        }
    }
}

struct Leaves(Arc<Mutex<Bench>>);

impl Drop for Leaves {
    fn drop(&mut self) {
        *open(&self.0) = Bench::Free;
    }
}

fn open<T>(kept: &Mutex<T>) -> MutexGuard<'_, T> {
    kept.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Trial {
    pub(super) fn of<T: Send + 'static>(
        &self,
        patience: Duration,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, Slow> {
        let _turn = open(&self.turn);
        {
            let mut bench = open(&self.bench);
            if *bench != Bench::Free {
                return Err(Slow::Held);
            }
            *bench = Bench::Taken;
        }
        let leaves = Leaves(Arc::clone(&self.bench));
        let (done, waits) = mpsc::channel();
        let hand = thread::Builder::new()
            .name("usta-picture".to_owned())
            .stack_size(ROOM_OF_THE_HAND);
        let begun = hand.spawn(move || {
            let made = panic::catch_unwind(AssertUnwindSafe(work));
            drop(leaves);
            let _ = done.send(made);
        });
        if begun.is_err() {
            return Err(Slow::Fell);
        }
        let made = match waits.recv_timeout(patience) {
            Ok(made) => made,
            Err(RecvTimeoutError::Disconnected) => return Err(Slow::Fell),
            Err(RecvTimeoutError::Timeout) => {
                let mut bench = open(&self.bench);
                if *bench == Bench::Taken {
                    *bench = Bench::Held;
                    return Err(Slow::TookTooLong);
                }
                drop(bench);
                waits.recv().map_err(|_| Slow::Fell)?
            }
        };
        made.map_err(|_| Slow::Fell)
    }
}

#[cfg(test)]
mod tests;
