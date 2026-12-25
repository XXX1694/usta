use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::doorstep::Doorstep;
use crate::forwarder::Forwarder;
use crate::rested::Rests;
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
    doorstep: Doorstep,
    token: Arc<str>,
    told: Arc<Mutex<Told>>,
}

impl Address {
    pub(crate) fn new(forwarder: &Forwarder, doorstep: Doorstep, token: &str) -> Self {
        Self {
            forwarder: forwarder.clone(),
            doorstep,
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
            self.forwarder.publish(self.doorstep.clone(), &self.token)?;
            *told = Told::Once;
        }
        Ok(())
    }

    pub(crate) fn withdraw(&self) {
        *self.told() = Told::Withdrawn;
        self.forwarder.retire(&self.doorstep, &self.token);
    }

    fn stands(&self) -> bool {
        let mut told = self.told();
        match *told {
            Told::NotYet | Told::Withdrawn => true,
            _ if self.forwarder.says(&self.doorstep, &self.token) => true,
            Told::Once if self.forwarder.is_gone() => {
                *told = Told::PutBack;
                self.forwarder
                    .publish(self.doorstep.clone(), &self.token)
                    .is_ok()
            }
            Told::Once | Told::PutBack => false,
        }
    }

    pub(crate) async fn watch(&self, news: &News) {
        let mut rests = Rests::default();
        loop {
            tokio::time::sleep(LOOKS_EVERY).await;
            let address = self.clone();
            let looked = tokio::task::spawn_blocking(move || {
                let over = rests.look(&address.forwarder);
                (address.stands(), over, rests)
            });
            let Ok((stands, over, back)) = looked.await else {
                return;
            };
            rests = back;
            for rest in &over {
                let (since, until) = (rest.from.to_rfc3339(), rest.until.to_rfc3339());
                tracing::warn!(%since, %until, "what Usta forbids was not checked for a while");
            }
            news.send_if_modified(|falls| {
                let is_changed = falls.address_changed(!stands);
                falls.rested(&over) || is_changed
            });
        }
    }
}
