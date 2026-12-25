mod away;
mod ends;
mod holder;
mod lent;
mod ports;
mod queue;
mod speech;
mod unsaid;

use std::path::PathBuf;
use std::sync::Arc;

use ade_bridge::{Falls, Tools};
use ade_core::{
    Arrives, BusEvent, DraftRefused, EventBus, QueueAsk, SessionId, StoreAsk, StoreTrouble,
    TerminalId, WindowId, Writes,
};
use ade_terminal::{FarOrder, SpawnOptions, Terminal, TerminalEvent};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};

use crate::place::Place;
use crate::wire::{LedgerIs, NotWritten, Outfit, Seen, Spawn, ToHost};
use ends::{Ends, Kept, held};
use holder::{Holder, Order};
use lent::Lent;
use queue::Queue;
use speech::{Answer, Speech, Tells};
use unsaid::Unsaid;

pub use ports::FarPorts;

type Opened = (Terminal, mpsc::UnboundedReceiver<TerminalEvent>);

pub struct Link {
    orders: mpsc::UnboundedSender<Order>,
    ends: Ends,
    trouble: watch::Receiver<Option<String>>,
    tells: Tells,
    here: Option<Arrives>,
    there: watch::Receiver<Vec<Seen>>,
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
            unsaid: Unsaid::default(),
            queue: Queue::default(),
        };
        runtime.spawn(holder.holds());
        Self {
            orders,
            ends,
            trouble,
            tells: told,
            here,
            there,
            flushes,
        }
    }

    pub fn there(&self) -> Vec<Seen> {
        self.there.borrow().clone()
    }

    pub fn asks_for_the_living(&self) {
        let _ = self.orders.send(Order::Say(ToHost::TellTheLiving));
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

    pub async fn stops_all(&self) -> bool {
        let (answer, stopped) = oneshot::channel();
        self.orders.send(Order::StopAll(answer)).is_ok() && stopped.await.is_ok()
    }

    pub fn wears(&self, outfit: Outfit) {
        let _ = self.orders.send(Order::Wear(outfit));
    }

    pub async fn asks_the_queue(&self, ask: QueueAsk) -> Option<Result<(), DraftRefused>> {
        let (tell, told) = oneshot::channel();
        self.orders.send(Order::Queue(ask, tell)).ok()?;
        told.await.ok()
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

    fn asks_to_write(&self, ask: StoreAsk) -> oneshot::Receiver<Result<(), NotWritten>> {
        let (answer, written) = oneshot::channel();
        let _ = self.orders.send(Order::Write(ask, Answer::Written(answer)));
        written
    }

    pub async fn writes(&self, ask: StoreAsk) -> Result<(), NotWritten> {
        let written = self.asks_to_write(ask).await;
        written.unwrap_or_else(|_| Err(NotWritten::nowhere()))
    }

    fn writes_and_waits(&self, ask: StoreAsk) -> Result<(), NotWritten> {
        let written = self.asks_to_write(ask).blocking_recv();
        written.unwrap_or_else(|_| Err(NotWritten::nowhere()))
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

    pub fn ends(&self, terminal: TerminalId) {
        let _ = self.orders.send(Order::Say(ToHost::End(terminal)));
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
        let is_ours = matches!(first, ToHost::Spawn(_));
        self.orders.send(Order::Say(first)).map_err(|_| gone())?;
        let mut waited_for = WaitedFor(is_ours.then(|| (self.orders.clone(), id)));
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
