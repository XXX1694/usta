mod backlog;
mod weight;

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::bus::{BusRecv, BusSubscription};
use crate::error::StoreTrouble;
use crate::store::Store;
use backlog::Backlog;

const ATTEMPTS_AT_CLOSE: u32 = 6;

type Flushed = oneshot::Sender<bool>;

pub struct Recorder {
    task: JoinHandle<()>,
    asks: mpsc::UnboundedSender<Flushed>,
    outage: watch::Receiver<Option<StoreTrouble>>,
}

impl Recorder {
    pub fn flush(&self) -> impl Future<Output = bool> + Send + use<> {
        let (done, flushed) = oneshot::channel();
        let asked = self.asks.send(done).is_ok();
        async move { asked && flushed.await.unwrap_or(false) }
    }

    pub fn outage(&self) -> watch::Receiver<Option<StoreTrouble>> {
        self.outage.clone()
    }

    pub fn finished(self) -> JoinHandle<()> {
        self.task
    }
}

pub fn spawn_recorder(store: Arc<Store>, mut subscription: BusSubscription) -> Recorder {
    let (asks, mut asked) = mpsc::unbounded_channel::<Flushed>();
    let (tells, outage) = watch::channel(None);
    let task = tokio::spawn(async move {
        let mut backlog = Backlog::telling(tells);
        let mut listening = true;
        let mut closed = false;
        while !closed {
            let mut waiting = Vec::new();
            let due_at = backlog.due_at();
            tokio::select! {
                biased;
                heard = subscription.recv() => closed = take(heard, &mut backlog),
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
            while !closed {
                match subscription.try_recv() {
                    Some(heard) => closed = take(heard, &mut backlog),
                    None => break,
                }
            }
            let due = backlog.due_at().is_some_and(|at| Instant::now() >= at);
            let mut late = Backlog::default();
            if due || closed || !waiting.is_empty() {
                closed |= write(&store, &mut backlog, &mut subscription, &mut late).await;
            }
            for ask in waiting {
                let _ = ask.send(backlog.is_empty());
            }
            backlog.append(late);
        }
        finish(&store, backlog).await;
    });
    Recorder { task, asks, outage }
}

async fn write(
    store: &Arc<Store>,
    backlog: &mut Backlog,
    subscription: &mut BusSubscription,
    late: &mut Backlog,
) -> bool {
    let mut closed = false;
    let mut writing = pin!(backlog.write(store));
    loop {
        tokio::select! {
            biased;
            () = &mut writing => return closed,
            heard = subscription.recv(), if !closed => closed = take(heard, late),
        }
    }
}

async fn finish(store: &Arc<Store>, mut backlog: Backlog) {
    for _ in 0..ATTEMPTS_AT_CLOSE {
        let Some(due_at) = backlog.due_at() else {
            break;
        };
        tokio::time::sleep_until(due_at).await;
        backlog.write(store).await;
    }
    if !backlog.is_empty() {
        tracing::error!(lost = backlog.len(), "events could not be stored");
    }
}

fn take(heard: BusRecv, backlog: &mut Backlog) -> bool {
    match heard {
        BusRecv::Event(event) => backlog.push(event),
        BusRecv::Lagged(skipped) => {
            tracing::warn!(skipped, "recorder lagged behind the event bus");
        }
        BusRecv::Closed => return true,
    }
    false
}
