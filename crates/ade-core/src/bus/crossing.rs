use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use tokio::sync::{Notify, broadcast};

use super::{BusEvent, BusRecv, EventBus, Listeners, Listening};

const MOST_WAITING: usize = 8_192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    ToTheHost,
    ToAWindow,
}

impl Way {
    fn may_skip(self, event: &BusEvent) -> bool {
        self == Way::ToAWindow
            && match event {
                BusEvent::Trace(row) => !row.is_a_card(),
                BusEvent::Session(_) | BusEvent::Activity(_) => true,
                _ => false,
            }
    }
}

#[derive(Default)]
struct Queue {
    waiting: VecDeque<BusEvent>,
    skipped: u64,
    is_closed: bool,
}

#[derive(Default)]
struct Shore {
    queue: Mutex<Queue>,
    is_news: Notify,
}

impl Shore {
    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn takes(&self, event: &BusEvent, way: Way) {
        let mut queue = self.queue();
        let is_behind = queue.skipped > 0 || queue.waiting.len() >= MOST_WAITING;
        if is_behind && way.may_skip(event) {
            queue.skipped += 1;
            return;
        }
        queue.waiting.push_back(event.clone());
        drop(queue);
        self.is_news.notify_one();
    }

    fn gives(&self) -> Option<BusRecv> {
        let mut queue = self.queue();
        if let Some(event) = queue.waiting.pop_front() {
            return Some(BusRecv::Event(event));
        }
        match std::mem::take(&mut queue.skipped) {
            0 => queue.is_closed.then_some(BusRecv::Closed),
            skipped => Some(BusRecv::Lagged(skipped)),
        }
    }
}

struct Ferry(Arc<Shore>);

impl Drop for Ferry {
    fn drop(&mut self) {
        self.0.queue().is_closed = true;
        self.0.is_news.notify_one();
    }
}

#[derive(Clone)]
pub struct Arrives {
    sender: broadcast::WeakSender<BusEvent>,
    listeners: Weak<Mutex<Listeners>>,
    who: u64,
}

impl Arrives {
    pub fn publish(&self, event: BusEvent) -> bool {
        let (Some(sender), Some(listeners)) = (self.sender.upgrade(), self.listeners.upgrade())
        else {
            return false;
        };
        let who = self.who;
        EventBus {
            sender,
            listeners,
            who,
        }
        .publish(event);
        true
    }
}

pub struct Crossing {
    shore: Arc<Shore>,
    arrives: Arrives,
    _listening: Listening,
}

impl Crossing {
    pub(super) fn over(bus: &EventBus, way: Way) -> Self {
        let shore = Arc::<Shore>::default();
        let ferry = Ferry(Arc::clone(&shore));
        let listening = bus.listen_as(|own| {
            Box::new(move |event, who| {
                if who != own {
                    ferry.0.takes(event, way);
                }
            })
        });
        Self {
            shore,
            arrives: Arrives {
                sender: bus.sender.downgrade(),
                listeners: Weak::clone(&listening.at),
                who: listening.id,
            },
            _listening: listening,
        }
    }

    pub fn arrives(&self) -> Arrives {
        self.arrives.clone()
    }

    pub fn is_empty(&self) -> bool {
        let queue = self.shore.queue();
        queue.waiting.is_empty() && queue.skipped == 0
    }

    pub fn leaves_now(&mut self) -> Option<BusRecv> {
        self.shore.gives()
    }

    pub async fn leaves(&mut self) -> BusRecv {
        loop {
            if let Some(told) = self.shore.gives() {
                return told;
            }
            self.shore.is_news.notified().await;
        }
    }
}
