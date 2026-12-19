use std::sync::Arc;

use tokio::task::JoinHandle;

use crate::bus::{BusEvent, BusRecv, BusSubscription};
use crate::store::Store;

const MAX_BATCH: usize = 256;

pub fn spawn_recorder(store: Arc<Store>, mut subscription: BusSubscription) -> JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            let mut batch = Vec::new();
            let mut closed = false;
            match subscription.recv().await {
                BusRecv::Event(event) => batch.push(event),
                BusRecv::Lagged(skipped) => {
                    tracing::warn!(skipped, "recorder lagged behind the event bus");
                }
                BusRecv::Closed => closed = true,
            }
            while batch.len() < MAX_BATCH && !closed {
                match subscription.try_recv() {
                    Some(BusRecv::Event(event)) => batch.push(event),
                    Some(BusRecv::Lagged(skipped)) => {
                        tracing::warn!(skipped, "recorder lagged behind the event bus");
                    }
                    Some(BusRecv::Closed) => closed = true,
                    None => break,
                }
            }
            if !batch.is_empty() {
                persist(&store, batch).await;
            }
            if closed {
                break;
            }
        }
    })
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
