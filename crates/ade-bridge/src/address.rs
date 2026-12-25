use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::doorstep::{Bound, Doorstep, Socket};
use crate::forwarder::Forwarder;
use crate::key::Key;
use crate::rested::Rests;
use crate::supervisor::News;

const LOOKS_EVERY: Duration = Duration::from_secs(5);
const LOOKS_AT_A_SOCKET_EVERY: Duration = Duration::from_secs(2);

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
    socket: Option<Arc<Socket>>,
    key: Key,
    told: Arc<Mutex<Told>>,
}

impl Address {
    pub(crate) fn new(forwarder: &Forwarder, bound: &Bound, key: &Key) -> io::Result<Self> {
        Ok(Self {
            forwarder: forwarder.clone(),
            doorstep: bound.doorstep()?,
            socket: bound.socket(),
            key: key.clone(),
            told: Arc::default(),
        })
    }

    pub(crate) fn doorstep(&self) -> &Doorstep {
        &self.doorstep
    }

    fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn announce(&self) -> io::Result<()> {
        let mut told = self.told();
        if *told == Told::NotYet {
            self.publishes()?;
            *told = Told::Once;
        }
        Ok(())
    }

    fn publishes(&self) -> io::Result<()> {
        self.forwarder
            .publish(self.doorstep.clone(), &self.key.now())
    }

    pub(crate) fn withdraw(&self) {
        *self.told() = Told::Withdrawn;
        if let Some(socket) = &self.socket {
            socket.is_left();
        }
        self.forwarder.retire(&self.doorstep, &self.key.now());
    }

    fn moves_back_in(&self, socket: &Socket) -> io::Result<()> {
        self.key.changes()?;
        socket.stands_again()?;
        self.publishes()
    }

    fn was_moved_out(&self) -> bool {
        let Some(socket) = self.socket.as_ref().filter(|it| !it.is_in_its_place()) else {
            return false;
        };
        match self.moves_back_in(socket) {
            Ok(()) => tracing::warn!("the socket of the bridge was gone or another's and is back"),
            Err(error) => tracing::error!(%error, "the bridge cannot stand at its socket again"),
        }
        true
    }

    fn stands(&self) -> bool {
        let mut told = self.told();
        match *told {
            Told::NotYet | Told::Withdrawn => true,
            _ if self.was_moved_out() => false,
            _ if self.forwarder.says(&self.doorstep, &self.key.now()) => true,
            Told::Once if self.forwarder.is_gone() => {
                *told = Told::PutBack;
                self.publishes().is_ok()
            }
            Told::Once | Told::PutBack => false,
        }
    }

    pub(crate) async fn watch(&self, news: &News) {
        let mut rests = Rests::default();
        loop {
            tokio::time::sleep(match self.socket {
                Some(_) => LOOKS_AT_A_SOCKET_EVERY,
                None => LOOKS_EVERY,
            })
            .await;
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
