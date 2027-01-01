mod agent;
mod asked;
mod begin;
mod deliver;
mod drive;
mod issue;
mod lamp;
mod learn;
mod let_go;
mod lid;
mod line;
mod mends;
mod morning;
mod need;
mod network;
mod phone;
mod places;
mod rise;
mod round;
mod routines;
mod said;
mod sight;
mod talk;
mod tells;
mod variants;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{Halts, Installer, OwnChecks, Recalls};
use ade_core::{
    Cause, DraftRefused, EventBus, QueueAsk, QueueNews, QueueReason, QueueTaskId, SendWhy,
    SessionId, Store, StoreError, TerminalId,
};
use ade_forge::Doors;
use ade_project::Approvals;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;

use crate::awake::{Need, Stands};
use crate::outbox::Outbox;
use crate::seats::Seats;
use crate::wire::Outfit;
use begin::Ready;
use deliver::{Delivered, Desk, HEARD_WITHIN};
use drive::Drive;
use mends::MendWord;
use said::Carried;

pub(crate) use said::picks_up_the_messages;

pub type Probe = Arc<dyn Fn() -> bool + Send + Sync>;
pub type Room = Arc<dyn Fn(&Path) -> Option<u64> + Send + Sync>;

#[derive(Clone)]
pub(crate) struct Grounds {
    pub(crate) seats: Arc<Seats>,
    pub(crate) checks: OwnChecks,
    pub(crate) halts: Halts,
    pub(crate) recalls: Recalls,
    pub(crate) hooks: Installer,
    pub(crate) approvals: Approvals,
    pub(crate) outfit: PathBuf,
    pub(crate) windows: watch::Receiver<usize>,
    pub(crate) stands: watch::Receiver<Stands>,
    pub(crate) need: watch::Sender<Need>,
    pub(crate) lid_closed: watch::Sender<bool>,
    pub(crate) lamp: watch::Sender<bool>,
    pub(crate) feels: Probe,
    pub(crate) room: Room,
    pub(crate) data: PathBuf,
    pub(crate) doors: Arc<dyn Doors>,
}

pub(crate) enum Word {
    Asked(QueueAsk, oneshot::Sender<Result<(), DraftRefused>>),
    Outfit(Outfit),
    Rests(oneshot::Sender<()>),
    Tells(Arc<Outbox>),
    Ready(QueueTaskId, Result<Ready, QueueReason>),
    SetUp(QueueTaskId, Option<String>),
    News(QueueTaskId, QueueNews),
    Delivered(QueueTaskId, TerminalId, SendWhy, Delivered),
    Ended(QueueTaskId, TerminalId, Option<Cause>),
    Feels(bool),
    Carried(SessionId, Result<Carried, String>),
    Mend(MendWord),
    Variants(variants::News),
}

pub(crate) struct Queue {
    words: mpsc::UnboundedSender<Word>,
    drives: JoinHandle<()>,
}

impl Drop for Queue {
    fn drop(&mut self) {
        self.drives.abort();
    }
}

impl Queue {
    pub(crate) async fn stands(
        store: Arc<Store>,
        bus: EventBus,
        grounds: Grounds,
    ) -> Result<Self, StoreError> {
        let (words, told) = mpsc::unbounded_channel();
        let desk = Desk {
            store,
            bus,
            seats: Arc::clone(&grounds.seats),
            patience: HEARD_WITHIN,
        };
        let drive = Drive::at(desk, grounds, words.clone(), told).await?;
        drive.wants_the_lamp_as_before();
        Ok(Self {
            words,
            drives: tokio::spawn(drive.runs()),
        })
    }

    pub(crate) async fn asks(&self, ask: QueueAsk) -> Result<(), DraftRefused> {
        let (tell, told) = oneshot::channel();
        let _ = self.words.send(Word::Asked(ask, tell));
        told.await.unwrap_or(Ok(()))
    }

    pub(crate) async fn rests(&self) {
        let (tell, told) = oneshot::channel();
        let _ = self.words.send(Word::Rests(tell));
        let _ = told.await;
    }

    pub(crate) fn wears(&self, outfit: Outfit) {
        let _ = self.words.send(Word::Outfit(outfit));
    }

    pub(crate) fn tells(&self, outbox: Arc<Outbox>) {
        let _ = self.words.send(Word::Tells(outbox));
    }
}
