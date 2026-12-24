use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::forwarder::Forwarder;
use crate::supervisor::News;

const LOOKS_EVERY: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Told {
    #[default]
    NotYet,
    Once,
    PutBack,
    Withdrawn,
}

#[derive(Clone)]
pub struct Address {
    forwarder: Forwarder,
    port: u16,
    token: Arc<str>,
    told: Arc<Mutex<Told>>,
}

impl Address {
    pub(crate) fn new(forwarder: &Forwarder, port: u16, token: &str) -> Self {
        Self {
            forwarder: forwarder.clone(),
            port,
            token: Arc::from(token),
            told: Arc::default(),
        }
    }

    fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn announce(&self) -> io::Result<()> {
        let mut told = self.told();
        if *told == Told::NotYet {
            self.forwarder.publish(self.port, &self.token)?;
            *told = Told::Once;
        }
        Ok(())
    }

    pub(crate) fn withdraw(&self) {
        *self.told() = Told::Withdrawn;
        self.forwarder.retire(self.port);
    }

    fn stands(&self) -> bool {
        let mut told = self.told();
        match *told {
            Told::NotYet | Told::Withdrawn => true,
            _ if self.forwarder.says(self.port, &self.token) => true,
            Told::Once if self.forwarder.is_gone() => {
                *told = Told::PutBack;
                self.forwarder.publish(self.port, &self.token).is_ok()
            }
            Told::Once | Told::PutBack => false,
        }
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
