use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    Arrives, BusEvent, EventBus, QueueAsk, SessionChange, SessionId, StoreAsk, StoreTrouble,
};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::ledger::Ledger;
use crate::outbox::Outbox;
use crate::queue::{Grounds, Queue};
use crate::windows::{Windows, told};
use crate::wire::{LedgerIs, NotWritten, Outfit, ToWindow};

const QUEUE_RESTS_WITHIN: Duration = Duration::from_secs(2);

pub(crate) enum Errand {
    Tells(Arrives, BusEvent),
    Writes(u64, StoreAsk, Arc<Outbox>),
    Asks(QueueAsk, Arc<Outbox>),
    Wears(Outfit),
    Reopens,
    Living(Arc<Outbox>, Arc<Windows>),
    Settles(SessionId, SessionChange),
    QueueRests(oneshot::Sender<()>),
    Closes(oneshot::Sender<()>),
}

pub(crate) struct Clerk {
    errands: mpsc::UnboundedSender<Errand>,
    ledger: watch::Receiver<LedgerIs>,
    works: JoinHandle<()>,
}

impl Drop for Clerk {
    fn drop(&mut self) {
        self.works.abort();
    }
}

impl Clerk {
    pub(crate) fn sits_down(
        bus: EventBus,
        store: Option<PathBuf>,
        grounds: Option<Grounds>,
    ) -> Self {
        let first = match store {
            Some(_) => LedgerIs::Opening { copies: false },
            None => LedgerIs::Nowhere,
        };
        let (tells, ledger) = watch::channel(first);
        let (errands, asked) = mpsc::unbounded_channel();
        let works = tokio::spawn(works(bus, store, grounds, tells, asked));
        Self {
            errands,
            ledger,
            works,
        }
    }

    pub(crate) fn ledger(&self) -> watch::Receiver<LedgerIs> {
        self.ledger.clone()
    }

    pub(crate) fn errands(&self) -> mpsc::UnboundedSender<Errand> {
        self.errands.clone()
    }

    pub(crate) fn takes(&self, errand: Errand) {
        if self.errands.send(errand).is_err() {
            tracing::error!("nobody takes what a window says any more");
        }
    }

    pub(crate) async fn lets_the_queue_rest(&self) {
        let (tell, told) = oneshot::channel();
        self.takes(Errand::QueueRests(tell));
        let _ = timeout(QUEUE_RESTS_WITHIN, told).await;
    }

    pub(crate) async fn finishes(&self) {
        let (tell, told) = oneshot::channel();
        self.takes(Errand::Closes(tell));
        let _ = told.await;
    }
}

async fn opens(
    file: PathBuf,
    bus: &EventBus,
    tells: &watch::Sender<LedgerIs>,
) -> Result<Ledger, NotWritten> {
    let copies = tells.clone();
    let opened = Ledger::opens(file, bus, move || {
        copies.send_replace(LedgerIs::Opening { copies: true });
    });
    let opened = opened.await;
    tells.send_replace(match &opened {
        Ok(_) => LedgerIs::Open,
        Err(shut) => LedgerIs::Shut(shut.clone()),
    });
    opened
}

async fn stands(
    ledger: &Result<Ledger, NotWritten>,
    bus: &EventBus,
    grounds: Option<&Grounds>,
) -> Option<Queue> {
    let (ledger, grounds) = ledger.as_ref().ok().zip(grounds)?;
    grounds.recalls.reads(ledger.store());
    match Queue::stands(ledger.store(), bus.clone(), grounds.clone()).await {
        Ok(queue) => Some(queue),
        Err(error) => {
            tracing::error!(%error, "the queue cannot be read");
            None
        }
    }
}

struct AbortOnDrop(JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn follows(
    mut outage: watch::Receiver<Option<StoreTrouble>>,
    tells: watch::Sender<LedgerIs>,
) {
    while outage.changed().await.is_ok() {
        tells.send_replace(match *outage.borrow_and_update() {
            Some(trouble) => LedgerIs::Failing(trouble),
            None => LedgerIs::Open,
        });
    }
}

async fn opens_and_follows(
    file: Option<&PathBuf>,
    bus: &EventBus,
    tells: &watch::Sender<LedgerIs>,
) -> (Result<Ledger, NotWritten>, Option<AbortOnDrop>) {
    let Some(file) = file else {
        return (Err(NotWritten::nowhere()), None);
    };
    let ledger = opens(file.clone(), bus, tells).await;
    if let Err(shut) = &ledger {
        tracing::error!(kind = ?shut.trouble, "the host writes nothing down");
    }
    let outage = ledger.as_ref().ok().map(Ledger::outage);
    let follows = outage.map(|outage| AbortOnDrop(tokio::spawn(follows(outage, tells.clone()))));
    (ledger, follows)
}

async fn works(
    bus: EventBus,
    store: Option<PathBuf>,
    grounds: Option<Grounds>,
    tells: watch::Sender<LedgerIs>,
    mut asked: mpsc::UnboundedReceiver<Errand>,
) {
    let (mut ledger, mut _follows) = opens_and_follows(store.as_ref(), &bus, &tells).await;
    let mut queue = stands(&ledger, &bus, grounds.as_ref()).await;
    while let Some(errand) = asked.recv().await {
        match (errand, &ledger) {
            (Errand::Tells(_, BusEvent::Change(id, change)), Ok(ledger)) => {
                ledger.changes(id, &change).await;
            }
            (Errand::Tells(arrives, BusEvent::Session(session)), Ok(ledger)) => {
                if ledger.knows(session.id).await {
                    tracing::warn!("a window sent the copy of a session the host knows");
                } else {
                    arrives.publish(BusEvent::Session(session));
                }
            }
            (Errand::Tells(arrives, event), _) => {
                arrives.publish(event);
            }
            (Errand::Settles(id, change), Ok(ledger)) => ledger.changes(id, &change).await,
            (Errand::Settles(..), Err(_)) => {}
            (Errand::Writes(number, ask, outbox), Ok(ledger)) => {
                let written = ledger.writes(ask).await;
                outbox.say(ToWindow::Written(number, written.err()));
            }
            (Errand::Writes(number, _, outbox), Err(shut)) => {
                outbox.say(ToWindow::Written(number, Some(shut.clone())));
            }
            (Errand::Living(outbox, windows), Ok(ledger)) => {
                for session in ledger.living() {
                    outbox.say(told(&BusEvent::Session(session)));
                }
                windows.tells_what_waits(&outbox);
                if let Some(queue) = &queue {
                    queue.tells(outbox);
                }
            }
            (Errand::Living(..), Err(_)) => {}
            (Errand::Reopens, Ok(_)) => {
                tells.send_replace(LedgerIs::Open);
            }
            (Errand::Reopens, Err(_)) => {
                (ledger, _follows) = opens_and_follows(store.as_ref(), &bus, &tells).await;
                queue = stands(&ledger, &bus, grounds.as_ref()).await;
            }
            (Errand::Asks(ask, outbox), _) => {
                let request = ask.request;
                if let Some(queue) = &queue {
                    let refused = queue.asks(ask).await.err();
                    outbox.say(ToWindow::Queued(request, refused));
                }
            }
            (Errand::Wears(outfit), _) => {
                if let Some(queue) = &queue {
                    queue.wears(outfit);
                }
            }
            (Errand::QueueRests(tell), _) => {
                if let Some(queue) = queue.take() {
                    queue.rests().await;
                }
                let _ = tell.send(());
            }
            (Errand::Closes(tell), ledger) => {
                queue = None;
                if let Ok(ledger) = ledger {
                    ledger.closes().await;
                }
                let _ = tell.send(());
            }
        }
    }
}
