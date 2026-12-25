mod holder;
mod lent;
mod speech;

use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::Tools;
use ade_core::{
    Arrives, BusEvent, EventBus, SessionId, StoreAsk, StoreTrouble, TerminalId, WindowId,
};
use ade_terminal::{FarOrder, SpawnOptions, Terminal, TerminalEvent};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};

use crate::place::Place;
use crate::wire::{LedgerIs, NotWritten, Spawn, ToHost};
use holder::{Ends, Holder, Kept, Order, held};
use lent::Lent;
use speech::Speech;

type Opened = (Terminal, mpsc::UnboundedReceiver<TerminalEvent>);

pub struct Link {
    orders: mpsc::UnboundedSender<Order>,
    ends: Ends,
    trouble: watch::Receiver<Option<String>>,
    ledger: watch::Receiver<LedgerIs>,
    tells_ledger: watch::Sender<LedgerIs>,
    missed: watch::Receiver<u64>,
    outage: watch::Receiver<Option<StoreTrouble>>,
    here: Option<Arrives>,
}

impl Link {
    pub fn begins(
        runtime: &Handle,
        place: Place,
        program: PathBuf,
        window: WindowId,
        bus: Option<&EventBus>,
    ) -> Self {
        let (orders, given) = mpsc::unbounded_channel();
        let (tells, trouble) = watch::channel(None);
        let (tells_ledger, ledger) = watch::channel(LedgerIs::Opening { copies: false });
        let (tells_missed, missed) = watch::channel(0);
        let (tells_outage, outage) = watch::channel(None);
        let speech = Speech::over(bus, tells_missed, tells_ledger.clone(), tells_outage);
        let here = speech.here();
        let ends = Ends::default();
        let holder = Holder {
            place,
            program,
            window,
            ends: Arc::clone(&ends),
            given,
            tells,
            speech,
            lent: Lent::default(),
            is_back: false,
        };
        runtime.spawn(holder.holds());
        Self {
            orders,
            ends,
            trouble,
            ledger,
            tells_ledger,
            missed,
            outage,
            here,
        }
    }

    pub fn outage(&self) -> watch::Receiver<Option<StoreTrouble>> {
        self.outage.clone()
    }

    pub fn tells_here(&self, event: BusEvent) {
        if let Some(here) = &self.here {
            here.publish(event);
        }
    }

    pub fn opens_the_ledger_again(&self) {
        self.tells_ledger
            .send_replace(LedgerIs::Opening { copies: false });
        let _ = self.orders.send(Order::Say(ToHost::Reopen));
    }

    pub fn lends(&self, tools: Arc<dyn Tools>) {
        let _ = self.orders.send(Order::Lend(tools));
    }

    pub async fn settles(&self) -> bool {
        let (answer, settled) = oneshot::channel();
        self.orders.send(Order::Settle(answer)).is_ok() && settled.await.is_ok()
    }

    pub fn ledger(&self) -> watch::Receiver<LedgerIs> {
        self.ledger.clone()
    }

    pub fn missed(&self) -> watch::Receiver<u64> {
        self.missed.clone()
    }

    pub async fn writes(&self, ask: StoreAsk) -> Result<(), NotWritten> {
        let (answer, written) = oneshot::channel();
        if self.orders.send(Order::Write(ask, answer)).is_err() {
            return Err(NotWritten::nowhere());
        }
        written.await.unwrap_or_else(|_| Err(NotWritten::nowhere()))
    }

    pub fn trouble(&self) -> watch::Receiver<Option<String>> {
        self.trouble.clone()
    }

    pub async fn opens(
        &self,
        session: Option<SessionId>,
        options: SpawnOptions,
    ) -> Result<Opened, String> {
        let id = TerminalId::new();
        let spawn = Spawn::of(id, session, &options);
        let orders = self.orders.clone();
        let (terminal, end, events) = Terminal::far(options, move |order| {
            let order = match order {
                FarOrder::Input(bytes) => ToHost::Input(id, bytes),
                FarOrder::Resize(size) => ToHost::Resize(id, size.into()),
                FarOrder::Leave => ToHost::Detach(id),
                FarOrder::End => ToHost::End(id),
            };
            orders.send(Order::Say(order)).is_ok()
        });
        let (begins, begun) = oneshot::channel();
        let kept = Kept {
            end,
            begins: Some(begins),
            is_told: false,
        };
        held(&self.ends).insert(id, kept);
        let gone = || "the host is gone".to_owned();
        self.orders
            .send(Order::Say(ToHost::Spawn(spawn)))
            .map_err(|_| gone())?;
        begun.await.map_err(|_| gone())??;
        Ok((terminal, events))
    }
}
