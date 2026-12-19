use std::future::Future;
use std::sync::Arc;

use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::bus::{BusEvent, BusRecv, BusSubscription};
use crate::store::Store;

const MAX_BATCH: usize = 256;

type Flushed = oneshot::Sender<()>;

pub struct Recorder {
    task: JoinHandle<()>,
    asks: mpsc::UnboundedSender<Flushed>,
}

impl Recorder {
    pub fn flush(&self) -> impl Future<Output = bool> + Send + use<> {
        let (done, flushed) = oneshot::channel();
        let asked = self.asks.send(done).is_ok();
        async move { asked && flushed.await.is_ok() }
    }

    pub fn finished(self) -> JoinHandle<()> {
        self.task
    }
}

pub fn spawn_recorder(store: Arc<Store>, mut subscription: BusSubscription) -> Recorder {
    let (asks, mut asked) = mpsc::unbounded_channel::<Flushed>();
    let task = tokio::spawn(async move {
        let mut listening = true;
        loop {
            let mut batch = Vec::new();
            let mut closed = false;
            let mut waiting = Vec::new();
            tokio::select! {
                biased;
                heard = subscription.recv() => closed = take(heard, &mut batch),
                ask = asked.recv(), if listening => match ask {
                    Some(ask) => waiting.push(ask),
                    None => listening = false,
                },
            }
            loop {
                while !closed {
                    match subscription.try_recv() {
                        Some(heard) => closed = take(heard, &mut batch),
                        None => break,
                    }
                    if batch.len() >= MAX_BATCH {
                        persist(&store, std::mem::take(&mut batch)).await;
                    }
                }
                if !batch.is_empty() {
                    persist(&store, std::mem::take(&mut batch)).await;
                }
                let known = waiting.len();
                while let Ok(ask) = asked.try_recv() {
                    waiting.push(ask);
                }
                if closed || waiting.len() == known {
                    break;
                }
            }
            for ask in waiting {
                let _ = ask.send(());
            }
            if closed {
                break;
            }
        }
    });
    Recorder { task, asks }
}

fn take(heard: BusRecv, batch: &mut Vec<BusEvent>) -> bool {
    match heard {
        BusRecv::Event(event) => batch.push(event),
        BusRecv::Lagged(skipped) => {
            tracing::warn!(skipped, "recorder lagged behind the event bus");
        }
        BusRecv::Closed => return true,
    }
    false
}

async fn persist(store: &Arc<Store>, batch: Vec<BusEvent>) {
    let store = Arc::clone(store);
    let outcome = tokio::task::spawn_blocking(move || store.record(&batch)).await;
    match outcome {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(%error, "failed to persist bus events"),
        Err(error) => tracing::warn!(%error, "recorder write task failed"),
    }
}
