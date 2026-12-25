use std::collections::BTreeMap;

use ade_core::{Arrives, BusEvent, BusRecv, Crossing, EventBus, StoreAsk, StoreTrouble, Way, wire};
use tokio::sync::{oneshot, watch};

use crate::letters::Letters;
use crate::wire::{LedgerIs, NotWritten, ToHost, ToWindow, Welcome};

pub(super) enum Answer {
    Written(oneshot::Sender<Result<(), NotWritten>>),
    Flushed(oneshot::Sender<bool>),
}

impl Answer {
    fn hears(self, error: Option<NotWritten>) {
        match self {
            Answer::Written(tell) => drop(tell.send(error.map_or(Ok(()), Err))),
            Answer::Flushed(tell) => drop(tell.send(error.is_none())),
        }
    }
}

struct Side {
    crossing: Crossing,
    arrives: Arrives,
}

pub(super) struct Speech {
    side: Option<Side>,
    letters: Letters,
    last_write: u64,
    writes: BTreeMap<u64, (StoreAsk, Answer)>,
    missed: watch::Sender<u64>,
    ledger: watch::Sender<LedgerIs>,
    outage: watch::Sender<Option<StoreTrouble>>,
    lost: watch::Sender<Vec<BusEvent>>,
}

impl Speech {
    pub(super) fn over(
        bus: Option<&EventBus>,
        missed: watch::Sender<u64>,
        ledger: watch::Sender<LedgerIs>,
        outage: watch::Sender<Option<StoreTrouble>>,
        lost: watch::Sender<Vec<BusEvent>>,
    ) -> Self {
        let side = bus.map(|bus| {
            let crossing = bus.crossing(Way::ToTheHost);
            let arrives = crossing.arrives();
            Side { crossing, arrives }
        });
        Self {
            side,
            letters: Letters::default(),
            last_write: 0,
            writes: BTreeMap::new(),
            missed,
            ledger,
            outage,
            lost,
        }
    }

    pub(super) fn here(&self) -> Option<Arrives> {
        self.side.as_ref().map(|side| side.arrives.clone())
    }

    pub(super) async fn leaves(&mut self) -> Option<BusEvent> {
        let Some(side) = &mut self.side else {
            return std::future::pending().await;
        };
        match side.crossing.leaves().await {
            BusRecv::Event(event) => Some(event),
            BusRecv::Lagged(_) => None,
            BusRecv::Closed => std::future::pending().await,
        }
    }

    pub(super) fn flushes(&mut self, answer: oneshot::Sender<bool>) -> Vec<ToHost> {
        let mut said = Vec::new();
        while let Some(BusRecv::Event(event)) = self.leaves_now() {
            said.extend(self.letter(&event));
        }
        said.push(self.asks(StoreAsk::Flush, Answer::Flushed(answer)));
        said
    }

    fn leaves_now(&mut self) -> Option<BusRecv> {
        self.side.as_mut()?.crossing.leaves_now()
    }

    pub(super) fn letter(&mut self, event: &BusEvent) -> Option<ToHost> {
        match self.letters.writes(event) {
            Ok(said) => Some(said),
            Err(error) => {
                tracing::error!(%error, "the host does not hear one event");
                None
            }
        }
    }

    pub(super) fn asks(&mut self, ask: StoreAsk, answer: Answer) -> ToHost {
        self.last_write += 1;
        self.writes.insert(self.last_write, (ask.clone(), answer));
        ToHost::Write(self.last_write, ask)
    }

    pub(super) fn begins_again(&mut self, welcome: &Welcome) -> Vec<ToHost> {
        self.learns(welcome.ledger.clone());
        let lost = self.letters.were_refused(&welcome.refused);
        self.are_lost(lost);
        let mut said = self.letters.again(welcome.heard);
        let writes = self.writes.iter();
        said.extend(writes.map(|(number, (ask, _))| ToHost::Write(*number, ask.clone())));
        said
    }

    pub(super) fn missed(&self, count: u64) {
        self.missed.send_modify(|missed| *missed += count);
    }

    pub(super) fn hears(&mut self, said: ToWindow) {
        match said {
            ToWindow::Event(written) => match (wire::read(&written), &self.side) {
                (Ok(event), Some(side)) => {
                    side.arrives.publish(event);
                }
                (Ok(_), None) => {}
                (Err(error), _) => {
                    tracing::warn!(%error, "an event of the host is passed over");
                    self.missed(1);
                }
            },
            ToWindow::Lagged(count) => self.missed(count),
            ToWindow::Refused(refusal) => {
                let lost = refusal.event.and_then(|it| self.letters.was_refused(it));
                if lost.is_some() {
                    let why = &refusal.why;
                    tracing::error!(%why, "the host did not take a word");
                }
                self.are_lost(lost);
            }
            ToWindow::Heard(number) => self.letters.were_heard(number),
            ToWindow::Written(number, error) => {
                if let Some((_, answer)) = self.writes.remove(&number) {
                    answer.hears(error);
                }
            }
            ToWindow::Ledger(ledger) => self.learns(ledger),
            _ => {}
        }
    }

    fn are_lost(&self, words: impl IntoIterator<Item = BusEvent>) {
        let mut words = words.into_iter().peekable();
        if words.peek().is_some() {
            self.lost.send_modify(|lost| lost.extend(words));
        }
    }

    fn learns(&self, ledger: LedgerIs) {
        self.outage.send_replace(match ledger {
            LedgerIs::Failing(trouble) => Some(trouble),
            _ => None,
        });
        self.ledger.send_replace(ledger);
    }
}
