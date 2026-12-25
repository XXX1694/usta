mod holder;
mod lent;
mod speech;
mod unsaid;

use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::{Falls, Tools};
use ade_core::{
    Arrives, BusEvent, EventBus, SessionId, StoreAsk, StoreTrouble, TerminalId, WindowId, Writes,
};
use ade_terminal::{FarOrder, SpawnOptions, Terminal, TerminalEvent};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};

use crate::place::Place;
use crate::wire::{LedgerIs, NotWritten, Spawn, ToHost};
use holder::{Ends, Holder, Kept, Order, held};
use lent::Lent;
use speech::{Answer, Speech, Tells};
use unsaid::Unsaid;

type Opened = (Terminal, mpsc::UnboundedReceiver<TerminalEvent>);

pub struct Link {
    orders: mpsc::UnboundedSender<Order>,
    ends: Ends,
    trouble: watch::Receiver<Option<String>>,
    tells: Tells,
    here: Option<Arrives>,
    flushes: mpsc::UnboundedSender<oneshot::Sender<bool>>,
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
        let told = Tells::default();
        let (flushes, flushed) = mpsc::unbounded_channel();
        let speech = Speech::over(bus, told.clone());
        let here = speech.here();
        let ends = Ends::default();
        let holder = Holder {
            place,
            program,
            window,
            ends: Arc::clone(&ends),
            given,
            flushed,
            tells,
            speech,
            lent: Lent::default(),
            is_back: false,
            unsaid: Unsaid::default(),
        };
        runtime.spawn(holder.holds());
        Self {
            orders,
            ends,
            trouble,
            tells: told,
            here,
            flushes,
        }
    }

    pub fn outage(&self) -> watch::Receiver<Option<StoreTrouble>> {
        self.tells.outage.subscribe()
    }

    pub fn tells_here(&self, event: BusEvent) {
        if let Some(here) = &self.here {
            here.publish(event);
        }
    }

    pub fn opens_the_ledger_again(&self) {
        let opening = LedgerIs::Opening { copies: false };
        self.tells.ledger.send_replace(opening);
        let _ = self.orders.send(Order::Say(ToHost::Reopen));
    }

    pub fn lends(&self, tools: Arc<dyn Tools>) {
        let _ = self.orders.send(Order::Lend(tools));
    }

    pub fn store_writes(&self) -> Writes {
        Writes::asked_through(self.flushes.clone())
    }

    pub fn lost(&self) -> watch::Receiver<Vec<BusEvent>> {
        self.tells.lost.subscribe()
    }

    pub fn ledger(&self) -> watch::Receiver<LedgerIs> {
        self.tells.ledger.subscribe()
    }

    pub fn falls(&self) -> watch::Receiver<Falls> {
        let mut falls = self.tells.falls.subscribe();
        falls.mark_changed();
        falls
    }

    pub fn missed(&self) -> watch::Receiver<u64> {
        self.tells.missed.subscribe()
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
    ) -> Result<Opened, String> {
        let id = TerminalId::new();
        let spawn = Spawn::of(id, session, &options);
        let orders = self.orders.clone();
        let (terminal, end, events) = Terminal::far(options, move |order| {
            let order = match order {
                FarOrder::Input(bytes) => ToHost::Input(id, bytes),
                FarOrder::Resize(size) => ToHost::Resize(id, size.into()),
                FarOrder::Palette(palette) => ToHost::Palette(palette.into()),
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
        let mut waited_for = WaitedFor(Some((self.orders.clone(), id)));
        begun.await.map_err(|_| gone())??;
        waited_for.0 = None;
        Ok((terminal, events))
    }
}

struct WaitedFor(Option<(mpsc::UnboundedSender<Order>, TerminalId)>);

impl Drop for WaitedFor {
    fn drop(&mut self) {
        if let Some((orders, terminal)) = self.0.take() {
            let _ = orders.send(Order::Say(ToHost::End(terminal)));
        }
    }
}
