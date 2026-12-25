mod agent;
mod asked;
mod begin;
mod deliver;
mod drive;
mod places;
mod rise;
mod round;
mod sight;

use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::Installer;
use ade_core::{
    Cause, DraftRefused, EventBus, QueueAsk, QueueReason, QueueTaskId, SendWhy, Store, StoreError,
    TerminalId,
};
use ade_project::Approvals;
use chrono::{DateTime, Utc};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::launch::Kit;
use crate::seats::Seats;
use begin::Ready;
use deliver::{Delivered, Desk, HEARD_WITHIN};
use drive::Drive;

#[derive(Clone)]
pub(crate) struct Grounds {
    pub(crate) worktrees: PathBuf,
    pub(crate) kit: PathBuf,
    pub(crate) approvals: Approvals,
    pub(crate) hooks: Installer,
    pub(crate) last_sign: Option<DateTime<Utc>>,
}

pub(crate) enum Word {
    Asked(QueueAsk, oneshot::Sender<Result<(), DraftRefused>>),
    Kit(Kit),
    Ready(QueueTaskId, Result<Ready, QueueReason>),
    Delivered(QueueTaskId, SendWhy, Delivered),
    Ended(QueueTaskId, TerminalId, Option<Cause>),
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
        seats: Arc<Seats>,
        grounds: Grounds,
    ) -> Result<Self, StoreError> {
        let (words, told) = mpsc::unbounded_channel();
        let desk = Desk {
            store,
            bus,
            seats,
            patience: HEARD_WITHIN,
        };
        let drive = Drive::at(desk, grounds, words.clone(), told).await?;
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

    pub(crate) fn has(&self, kit: Kit) {
        let _ = self.words.send(Word::Kit(kit));
    }
}
