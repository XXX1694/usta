mod holder;
mod lent;
mod speech;

use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::Tools;
use ade_core::{
    Arrives, BusEvent, EventBus, SessionId, StoreAsk, StoreTrouble, TerminalId, WindowId, Writes,
};
use ade_terminal::{FarOrder, MOST_UNREAD, SpawnOptions, Terminal, TerminalEvent};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};

use crate::place::Place;
use crate::wire::{LedgerIs, NotWritten, Seen, Spawn, ToHost};
use holder::{Ends, Holder, Kept, Order, held};
use lent::Lent;
use speech::{Answer, Speech};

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
    there: watch::Receiver<Vec<Seen>>,
    flushes: mpsc::UnboundedSender<oneshot::Sender<bool>>,
    lost: watch::Receiver<Vec<BusEvent>>,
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
        let (tells_lost, lost) = watch::channel(Vec::new());
        let (flushes, flushed) = mpsc::unbounded_channel();
        let speech = Speech::over(
            bus,
            tells_missed,
            tells_ledger.clone(),
            tells_outage,
            tells_lost,
        );
        let here = speech.here();
        let (tells_there, there) = watch::channel(Vec::new());
        let ends = Ends::default();
        let holder = Holder {
            place,
            program,
            window,
            ends: Arc::clone(&ends),
            given,
            flushed,
            tells,
            tells_there,
            speech,
            lent: Lent::default(),
            is_back: false,
            stops: None,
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
            there,
            flushes,
            lost,
        }
    }

    pub fn there(&self) -> Vec<Seen> {
        self.there.borrow().clone()
    }

    pub fn asks_for_the_living(&self) {
        let _ = self.orders.send(Order::Say(ToHost::TellTheLiving));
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

    pub async fn stops_all(&self) -> bool {
        let (answer, stopped) = oneshot::channel();
        self.orders.send(Order::StopAll(answer)).is_ok() && stopped.await.is_ok()
    }

    pub fn store_writes(&self) -> Writes {
        Writes::asked_through(self.flushes.clone())
    }

    pub fn lost(&self) -> watch::Receiver<Vec<BusEvent>> {
        self.lost.clone()
    }

    pub fn ledger(&self) -> watch::Receiver<LedgerIs> {
        self.ledger.clone()
    }

    pub fn missed(&self) -> watch::Receiver<u64> {
        self.missed.clone()
    }

    pub async fn writes(&self, ask: StoreAsk) -> Result<(), NotWritten> {
        let (answer, written) = oneshot::channel();
        if self
            .orders
            .send(Order::Write(ask, Answer::Written(answer)))
            .is_err()
        {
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
        about: Value,
    ) -> Result<Opened, String> {
        let id = TerminalId::new();
        let spawn = Spawn::of(id, session, &options).about(about);
        self.begins_with(id, options, ToHost::Spawn(spawn)).await
    }

    pub async fn shows(&self, id: TerminalId, options: SpawnOptions) -> Result<Opened, String> {
        self.begins_with(id, options, ToHost::Attach(id)).await
    }

    async fn begins_with(
        &self,
        id: TerminalId,
        options: SpawnOptions,
        first: ToHost,
    ) -> Result<Opened, String> {
        let orders = self.orders.clone();
        let (terminal, end, events) = Terminal::far(options, move |order| {
            let order = match order {
                FarOrder::Input(bytes) if bytes.len() > MOST_UNREAD => {
                    tracing::warn!(bytes = bytes.len(), "too much is pasted at once");
                    return true;
                }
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
        self.orders.send(Order::Say(first)).map_err(|_| gone())?;
        begun.await.map_err(|_| gone())??;
        Ok((terminal, events))
    }
}
