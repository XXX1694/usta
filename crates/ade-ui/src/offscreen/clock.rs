use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use gpui_kit::{ActivityGuard, PlatformDispatcher, Priority, RunnableVariant};

const WORKERS: usize = 4;

#[derive(Default)]
struct Moment {
    passed: Duration,
    tickets: u64,
    waiting: BTreeMap<(Duration, u64), RunnableVariant>,
}

pub struct Clock {
    real: Arc<dyn PlatformDispatcher>,
    began: Instant,
    moment: Mutex<Moment>,
    work: Mutex<Sender<RunnableVariant>>,
    busy: Arc<AtomicUsize>,
}

impl Clock {
    pub fn stopped(real: Arc<dyn PlatformDispatcher>) -> Arc<Self> {
        let (work, waiting) = channel();
        let busy = Arc::new(AtomicUsize::new(0));
        let waiting = Arc::new(Mutex::new(waiting));
        for _ in 0..WORKERS {
            let (waiting, busy) = (Arc::clone(&waiting), Arc::clone(&busy));
            thread::spawn(move || labour(&waiting, &busy));
        }
        Arc::new(Self {
            real,
            began: Instant::now(),
            moment: Mutex::default(),
            work: Mutex::new(work),
            busy,
        })
    }

    pub fn passed(&self) -> Duration {
        self.moment().passed
    }

    pub fn is_idle(&self) -> bool {
        self.busy.load(Ordering::SeqCst) == 0
    }

    pub fn move_to(&self, passed: Duration) {
        let due = {
            let mut moment = self.moment();
            let now = moment.passed.max(passed);
            moment.passed = now;
            let later = moment.waiting.split_off(&(now, u64::MAX));
            std::mem::replace(&mut moment.waiting, later)
        };
        for runnable in due.into_values() {
            self.hand_over(runnable);
        }
    }

    fn hand_over(&self, runnable: RunnableVariant) {
        self.busy.fetch_add(1, Ordering::SeqCst);
        let work = self.work.lock().unwrap_or_else(PoisonError::into_inner);
        if work.send(runnable).is_err() {
            self.busy.fetch_sub(1, Ordering::SeqCst);
        }
    }

    fn moment(&self) -> MutexGuard<'_, Moment> {
        self.moment.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Turn<'a>(&'a AtomicUsize);

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

fn labour(waiting: &Mutex<Receiver<RunnableVariant>>, busy: &AtomicUsize) {
    loop {
        let next = waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recv();
        let Ok(runnable) = next else {
            return;
        };
        let _turn = Turn(busy);
        runnable.run();
    }
}

impl PlatformDispatcher for Clock {
    fn is_main_thread(&self) -> bool {
        self.real.is_main_thread()
    }

    fn dispatch(&self, runnable: RunnableVariant, _: Priority) {
        self.hand_over(runnable);
    }

    fn dispatch_on_main_thread(&self, runnable: RunnableVariant, priority: Priority) {
        self.real.dispatch_on_main_thread(runnable, priority);
    }

    fn dispatch_after(&self, duration: Duration, runnable: RunnableVariant) {
        let mut moment = self.moment();
        moment.tickets += 1;
        let place = (moment.passed + duration, moment.tickets);
        moment.waiting.insert(place, runnable);
    }

    fn spawn_realtime(&self, work: Box<dyn FnOnce() + Send>) {
        self.real.spawn_realtime(work);
    }

    fn now(&self) -> Instant {
        self.began + self.passed()
    }

    fn prevent_app_nap(&self, reason: &str) -> ActivityGuard {
        self.real.prevent_app_nap(reason)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::BackgroundExecutor;

    use super::*;

    struct Elsewhere;

    impl PlatformDispatcher for Elsewhere {
        fn is_main_thread(&self) -> bool {
            false
        }

        fn dispatch(&self, runnable: RunnableVariant, _: Priority) {
            runnable.run();
        }

        fn dispatch_on_main_thread(&self, runnable: RunnableVariant, _: Priority) {
            runnable.run();
        }

        fn dispatch_after(&self, _: Duration, _: RunnableVariant) {}

        fn spawn_realtime(&self, _: Box<dyn FnOnce() + Send>) {}
    }

    fn rest(clock: &Clock) {
        while !clock.is_idle() {
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn time_moves_only_as_far_as_it_is_told() {
        let clock = Clock::stopped(Arc::new(Elsewhere));
        let executor = BackgroundExecutor::new(clock.clone());
        let began = executor.now();
        let rung = Arc::new(AtomicUsize::new(0));
        for millis in [10, 20, 40] {
            let (rung, timer) = (
                Arc::clone(&rung),
                executor.timer(Duration::from_millis(millis)),
            );
            executor
                .spawn(async move {
                    timer.await;
                    rung.fetch_add(1, Ordering::SeqCst);
                })
                .detach();
        }
        thread::sleep(Duration::from_millis(60));
        rest(&clock);
        assert_eq!(executor.now(), began);
        assert_eq!(rung.load(Ordering::SeqCst), 0);

        clock.move_to(Duration::from_millis(20));
        rest(&clock);
        assert_eq!(executor.now(), began + Duration::from_millis(20));
        assert_eq!(rung.load(Ordering::SeqCst), 2);

        clock.move_to(Duration::from_millis(5));
        assert_eq!(clock.passed(), Duration::from_millis(20));
        clock.move_to(Duration::from_millis(40));
        rest(&clock);
        assert_eq!(rung.load(Ordering::SeqCst), 3);
    }
}
