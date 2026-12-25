use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use tokio::sync::{Notify, mpsc};

use super::{BusEvent, BusRecv, EventBus, Listening};

const MOST_WAITING: usize = 8_192;

#[derive(Default)]
struct Pressure {
    waiting: AtomicUsize,
    skipped: AtomicU64,
    is_news: Notify,
}

pub struct Crossing {
    bus: EventBus,
    leaves: mpsc::UnboundedReceiver<BusEvent>,
    pressure: Arc<Pressure>,
    listening: Listening,
}

#[derive(Clone)]
pub struct Arrives {
    bus: EventBus,
    who: u64,
}

impl Arrives {
    pub fn publish(&self, event: BusEvent) {
        self.bus.publish_from(self.who, event);
    }
}

impl Crossing {
    pub(super) fn over(bus: &EventBus) -> Self {
        let (tell, leaves) = mpsc::unbounded_channel();
        let pressure = Arc::<Pressure>::default();
        let kept = Arc::clone(&pressure);
        let listening = bus.listen_as(|own| {
            Box::new(move |event, who| {
                if who == own {
                    return;
                }
                if event.is_kept() && kept.waiting.load(Ordering::Acquire) >= MOST_WAITING {
                    kept.skipped.fetch_add(1, Ordering::AcqRel);
                    kept.is_news.notify_one();
                    return;
                }
                kept.waiting.fetch_add(1, Ordering::AcqRel);
                let _ = tell.send(event.clone());
            })
        });
        Self {
            bus: bus.clone(),
            leaves,
            pressure,
            listening,
        }
    }

    pub fn arrives(&self) -> Arrives {
        Arrives {
            bus: self.bus.clone(),
            who: self.listening.id,
        }
    }

    pub async fn leaves(&mut self) -> BusRecv {
        loop {
            let skipped = self.pressure.skipped.swap(0, Ordering::AcqRel);
            if skipped > 0 {
                return BusRecv::Lagged(skipped);
            }
            tokio::select! {
                biased;
                event = self.leaves.recv() => {
                    let Some(event) = event else {
                        return BusRecv::Closed;
                    };
                    self.pressure.waiting.fetch_sub(1, Ordering::AcqRel);
                    return BusRecv::Event(event);
                }
                () = self.pressure.is_news.notified() => {}
            }
        }
    }
}
