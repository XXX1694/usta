use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use tokio::sync::watch;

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
    bench: Arc<watch::Sender<Bench>>,
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            turn: Arc::default(),
            bench: Arc::new(watch::Sender::new(Bench::Free)),
        }
    }
}

struct Leaves(Arc<watch::Sender<Bench>>);

impl Drop for Leaves {
    fn drop(&mut self) {
        self.0.send_replace(Bench::Free);
    }
}

fn turns(bench: &watch::Sender<Bench>, from: Bench, to: Bench) -> bool {
    bench.send_if_modified(|bench| {
        let is_so = *bench == from;
        if is_so {
            *bench = to;
        }
        is_so
    })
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
        if !turns(&self.bench, Bench::Free, Bench::Taken) {
            return Err(Slow::Held);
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
                if turns(&self.bench, Bench::Taken, Bench::Held) {
                    return Err(Slow::TookTooLong);
                }
                waits.recv().map_err(|_| Slow::Fell)?
            }
        };
        made.map_err(|_| Slow::Fell)
    }

    pub(super) fn free(&self) -> impl Future<Output = ()> + use<> {
        let mut bench = self.bench.subscribe();
        async move {
            let _ = bench.wait_for(|bench| *bench == Bench::Free).await;
        }
    }
}

#[cfg(test)]
mod tests;
