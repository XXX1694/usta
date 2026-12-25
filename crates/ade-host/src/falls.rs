use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ade_bridge::Falls;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::outbox::Outbox;
use crate::wire::ToWindow;

pub(crate) struct Fell {
    now: watch::Receiver<Falls>,
    was_misled_alone: Arc<AtomicBool>,
    remembers: JoinHandle<()>,
}

impl Drop for Fell {
    fn drop(&mut self) {
        self.remembers.abort();
    }
}

async fn remembers(
    mut falls: watch::Receiver<Falls>,
    windows: watch::Receiver<usize>,
    was_misled_alone: Arc<AtomicBool>,
) {
    while falls.changed().await.is_ok() {
        if falls.borrow_and_update().is_misled() && *windows.borrow() == 0 {
            was_misled_alone.store(true, Ordering::Release);
        }
    }
}

impl Fell {
    pub(crate) fn with(falls: watch::Receiver<Falls>, windows: watch::Receiver<usize>) -> Self {
        let was_misled_alone = Arc::<AtomicBool>::default();
        let remembers = remembers(falls.clone(), windows, Arc::clone(&was_misled_alone));
        Self {
            now: falls,
            was_misled_alone,
            remembers: tokio::spawn(remembers),
        }
    }

    pub(crate) async fn is_told_to(&self, outbox: &Outbox) {
        let mut falls = self.now.clone();
        if self.was_misled_alone.swap(false, Ordering::AcqRel) {
            let mut then = falls.borrow().clone();
            then.address_changed(true);
            outbox.say(ToWindow::Falls(then));
        }
        falls.mark_changed();
        while falls.changed().await.is_ok() {
            outbox.say(ToWindow::Falls(falls.borrow_and_update().clone()));
        }
    }
}
