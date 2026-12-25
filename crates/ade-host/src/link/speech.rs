use std::collections::BTreeMap;

use ade_core::{
    Arrives, BusEvent, BusRecv, Crossing, EventBus, StoreAsk, StoreTrouble, Way, wire,
};
use tokio::sync::{oneshot, watch};

use crate::letters::Letters;
use crate::wire::{LedgerIs, NotWritten, ToHost, ToWindow};

pub(super) type Answer = oneshot::Sender<Result<(), NotWritten>>;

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
    settles: Vec<oneshot::Sender<()>>,
}

impl Speech {
    pub(super) fn over(
        bus: Option<&EventBus>,
        missed: watch::Sender<u64>,
        ledger: watch::Sender<LedgerIs>,
        outage: watch::Sender<Option<StoreTrouble>>,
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
            settles: Vec::new(),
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

    pub(super) fn begins_again(&mut self, heard: u64, ledger: LedgerIs) -> Vec<ToHost> {
        self.learns(ledger);
        let mut said = self.letters.again(heard);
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
            ToWindow::Heard(number) => self.letters.were_heard(number),
            ToWindow::Written(number, error) => {
                if let Some((_, answer)) = self.writes.remove(&number) {
                    let _ = answer.send(error.map_or(Ok(()), Err));
                }
            }
            ToWindow::Ledger(ledger) => self.learns(ledger),
            _ => {}
        }
        self.tells_if_settled();
    }

    fn learns(&self, ledger: LedgerIs) {
        self.outage.send_replace(match ledger {
            LedgerIs::Failing(trouble) => Some(trouble),
            _ => None,
        });
        self.ledger.send_replace(ledger);
    }

    pub(super) fn settles(&mut self, answer: oneshot::Sender<()>) {
        self.settles.push(answer);
        self.tells_if_settled();
    }

    fn tells_if_settled(&mut self) {
        let side = self.side.as_ref();
        let is_told = side.is_none_or(|side| side.crossing.is_empty());
        if is_told && self.letters.is_empty() && self.writes.is_empty() {
            for answer in self.settles.drain(..) {
                let _ = answer.send(());
            }
        }
    }
}
