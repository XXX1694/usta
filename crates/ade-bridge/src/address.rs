use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::forwarder::Forwarder;
use crate::supervisor::News;

const LOOKS_EVERY: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub struct Address {
    forwarder: Forwarder,
    port: u16,
    token: Arc<str>,
    is_told: Arc<AtomicBool>,
}

impl Address {
    pub(crate) fn new(forwarder: &Forwarder, port: u16, token: &str) -> Self {
        Self {
            forwarder: forwarder.clone(),
            port,
            token: Arc::from(token),
            is_told: Arc::default(),
        }
    }

    pub fn announce(&self) -> io::Result<()> {
        self.forwarder.publish(self.port, &self.token)?;
        self.is_told.store(true, Ordering::SeqCst);
        Ok(())
    }

    fn stands(&self) -> bool {
        !self.is_told.load(Ordering::SeqCst) || self.forwarder.says(self.port, &self.token)
    }

    pub(crate) async fn watch(&self, news: &News) {
        loop {
            tokio::time::sleep(LOOKS_EVERY).await;
            let address = self.clone();
            let looked = tokio::task::spawn_blocking(move || address.stands()).await;
            let is_changed = looked.is_ok_and(|stands| !stands);
            news.send_if_modified(|falls| falls.address_changed(is_changed));
        }
    }
}
