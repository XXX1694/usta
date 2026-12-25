use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{Arrives, BusEvent, BusRecv, Crossing, EventBus, Way, WindowId, wire};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::clerk::{Clerk, Errand};
use crate::letters::LONGEST_EVENT;
use crate::outbox::Outbox;
use crate::wire::{LedgerIs, ToWindow};

const MOST_REMEMBERED: usize = 64;

#[derive(Default)]
struct Known {
    heard: u64,
    bridge: Option<Bridge>,
    seen: u64,
}

struct Bridge {
    arrives: Arrives,
    outbox: Arc<Outbox>,
    carries: JoinHandle<()>,
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.carries.abort();
        self.outbox.closes();
    }
}

#[derive(Default)]
struct All {
    known: HashMap<WindowId, Known>,
    clock: u64,
}

pub(crate) struct Windows {
    bus: EventBus,
    all: Mutex<All>,
}

pub(crate) fn told(event: &BusEvent) -> ToWindow {
    match wire::write(event) {
        Ok(written) if written.len() <= LONGEST_EVENT => ToWindow::Event(written),
        Ok(_) => ToWindow::Lagged(1),
        Err(error) => {
            tracing::error!(%error, "an event cannot be told to a window");
            ToWindow::Lagged(1)
        }
    }
}

async fn carries(
    mut crossing: Crossing,
    mut ledger: watch::Receiver<LedgerIs>,
    outbox: Arc<Outbox>,
) {
    let mut may_change = true;
    loop {
        let said = tokio::select! {
            biased;
            changed = ledger.changed(), if may_change => {
                may_change = changed.is_ok();
                ToWindow::Ledger(ledger.borrow_and_update().clone())
            }
            left = crossing.leaves() => match left {
                BusRecv::Event(event) => told(&event),
                BusRecv::Lagged(count) => ToWindow::Lagged(count),
                BusRecv::Closed => return,
            },
        };
        outbox.has_room().await;
        outbox.say(said);
    }
}

impl Windows {
    pub(crate) fn on(bus: EventBus) -> Self {
        Self {
            bus,
            all: Mutex::default(),
        }
    }

    fn all(&self) -> MutexGuard<'_, All> {
        self.all.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn welcomes(
        &self,
        window: WindowId,
        outbox: &Arc<Outbox>,
        mut ledger: watch::Receiver<LedgerIs>,
        welcome: impl FnOnce(u64, LedgerIs) -> ToWindow,
    ) {
        let mut all = self.all();
        all.clock += 1;
        let now = all.clock;
        let known = all.known.entry(window).or_default();
        known.seen = now;
        known.bridge = None;
        let crossing = self.bus.crossing(Way::ToAWindow);
        let now = ledger.borrow_and_update().clone();
        outbox.say(welcome(known.heard, now));
        known.bridge = Some(Bridge {
            arrives: crossing.arrives(),
            outbox: Arc::clone(outbox),
            carries: tokio::spawn(carries(crossing, ledger, Arc::clone(outbox))),
        });
        all.forgets_the_oldest();
    }

    pub(crate) fn says(
        &self,
        window: WindowId,
        number: u64,
        written: &[u8],
        clerk: &Clerk,
    ) -> Option<u64> {
        let mut all = self.all();
        let known = all.known.get_mut(&window)?;
        if number <= known.heard {
            return Some(known.heard);
        }
        known.heard = number;
        let arrives = known.bridge.as_ref().map(|bridge| bridge.arrives.clone());
        drop(all);
        match wire::read(written) {
            Ok(event) => {
                if let Some(arrives) = arrives {
                    clerk.takes(Errand::Tells(arrives, event));
                }
            }
            Err(error) => tracing::warn!(%error, "a window said what the host cannot read"),
        }
        Some(number)
    }

    pub(crate) fn goes(&self, window: WindowId, outbox: &Arc<Outbox>) {
        if let Some(known) = self.all().known.get_mut(&window) {
            let is_this = |bridge: &mut Bridge| Arc::ptr_eq(&bridge.outbox, outbox);
            known.bridge.take_if(is_this);
        }
    }
}

impl All {
    fn forgets_the_oldest(&mut self) {
        while self.known.len() > MOST_REMEMBERED {
            let gone = self
                .known
                .iter()
                .filter(|(_, known)| known.bridge.is_none());
            let Some(oldest) = gone.min_by_key(|(_, known)| known.seen).map(|(id, _)| *id) else {
                return;
            };
            self.known.remove(&oldest);
        }
    }
}
