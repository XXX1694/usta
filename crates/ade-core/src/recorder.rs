mod backlog;
mod losses;
mod weight;

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::bus::{BusEvent, BusQueue};
use crate::error::StoreTrouble;
use crate::store::Store;
use backlog::{Backlog, MANY};

const ATTEMPTS_AT_CLOSE: u32 = 6;

type Flushed = oneshot::Sender<bool>;

#[derive(Clone)]
pub struct Writes {
    asks: mpsc::UnboundedSender<Flushed>,
    count: Arc<AtomicUsize>,
}

impl Writes {
    pub fn asked_through(asks: mpsc::UnboundedSender<oneshot::Sender<bool>>) -> Self {
        Self {
            asks,
            count: Arc::default(),
        }
    }

    pub fn flush(&self) -> impl Future<Output = bool> + Send + use<> {
        let (done, flushed) = oneshot::channel();
        let asked = self.asks.send(done).is_ok();
        async move { asked && flushed.await.unwrap_or(false) }
    }

    pub fn is_over(&self) -> bool {
        self.asks.is_closed()
    }

    pub fn unsaved(&self) -> usize {
        self.count.load(Ordering::Relaxed)
    }
}

pub struct Recorder {
    task: JoinHandle<()>,
    writes: Writes,
    outage: watch::Receiver<Option<StoreTrouble>>,
}

impl Recorder {
    pub fn flush(&self) -> impl Future<Output = bool> + Send + use<> {
        self.writes.flush()
    }

    pub fn writes(&self) -> Writes {
        self.writes.clone()
    }

    pub fn unsaved(&self) -> usize {
        let lines = self.writes.unsaved();
        match *self.outage.borrow() {
            None if lines <= MANY => 0,
            _ => lines,
        }
    }

    pub fn outage(&self) -> watch::Receiver<Option<StoreTrouble>> {
        self.outage.clone()
    }

    pub fn finished(self) -> JoinHandle<()> {
        self.task
    }
}

struct Desk {
    store: Arc<Store>,
    heard: BusQueue,
    backlog: Backlog,
    is_closed: bool,
}

pub fn spawn_recorder(store: Arc<Store>, heard: BusQueue) -> Recorder {
    let (asks, mut asked) = mpsc::unbounded_channel::<Flushed>();
    let (tells, outage) = watch::channel(None);
    let mut desk = Desk {
        store,
        heard,
        backlog: Backlog::telling(tells),
        is_closed: false,
    };
    let count = desk.backlog.count();
    let task = tokio::spawn(async move {
        let mut listening = true;
        while !desk.is_closed {
            let mut waiting = Vec::new();
            let due_at = desk.backlog.due_at();
            tokio::select! {
                biased;
                heard = desk.heard.recv() => desk.take(heard),
                ask = asked.recv(), if listening => match ask {
                    Some(ask) => waiting.push(ask),
                    None => listening = false,
                },
                () = tokio::time::sleep_until(due_at.unwrap_or_else(Instant::now)),
                    if due_at.is_some() => {}
            }
            while let Ok(ask) = asked.try_recv() {
                waiting.push(ask);
            }
            while let Some(event) = desk.heard.try_recv() {
                desk.backlog.push(event);
            }
            let mark = desk.backlog.end();
            let due = desk.backlog.due_at().is_some_and(|at| Instant::now() >= at);
            if due || desk.is_closed || !waiting.is_empty() {
                desk.write_up_to(mark).await;
            }
            for ask in waiting {
                let _ = ask.send(desk.backlog.is_stored_up_to(mark));
            }
            desk.tell_of_losses();
        }
        desk.finish().await;
    });
    Recorder {
        task,
        writes: Writes { asks, count },
        outage,
    }
}

impl Desk {
    fn take(&mut self, heard: Option<BusEvent>) {
        match heard {
            Some(event) => self.backlog.push(event),
            None => self.is_closed = true,
        }
    }

    async fn write_up_to(&mut self, mark: u64) {
        while !self.backlog.is_stored_up_to(mark) {
            let (batch, store) = (self.backlog.next_batch(), Arc::clone(&self.store));
            let mut writing = tokio::task::spawn_blocking(move || store.record(&batch));
            let outcome = loop {
                tokio::select! {
                    biased;
                    outcome = &mut writing => break outcome,
                    heard = self.heard.recv(), if !self.is_closed => self.take(heard),
                }
            };
            if !self.backlog.learn(outcome) {
                return;
            }
        }
    }

    fn tell_of_losses(&mut self) {
        for row in self.backlog.news_of_losses() {
            match self.heard.bus() {
                Some(bus) => {
                    bus.publish_trace(row);
                }
                None => self.backlog.push(BusEvent::Trace(Arc::new(row))),
            }
        }
    }

    async fn finish(&mut self) {
        for _ in 0..ATTEMPTS_AT_CLOSE {
            let Some(due_at) = self.backlog.due_at() else {
                break;
            };
            tokio::time::sleep_until(due_at).await;
            self.write_up_to(self.backlog.end()).await;
            self.tell_of_losses();
        }
        if !self.backlog.is_empty() {
            tracing::error!(lost = self.backlog.len(), "events could not be stored");
        }
    }
}
