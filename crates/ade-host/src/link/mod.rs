mod speech;

use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_core::{
    Arrives, BusEvent, EventBus, SessionId, StoreAsk, StoreTrouble, TerminalId, WindowId, Writes,
};
use ade_terminal::{FarEnd, FarOrder, SpawnOptions, Terminal, TerminalEvent};
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::net::unix::OwnedReadHalf;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::sleep;

use crate::frame::{Frame, LONGEST_FROM_A_WINDOW};
use crate::place::Place;
use crate::serve::BUILD;
use crate::start::enter;
use crate::wire::{Hello, LedgerIs, NotWritten, PROTOCOL, Spawn, ToHost, ToWindow, Welcome};
use speech::{Answer, Speech};

const FIRST_PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(5);
const A_FRAME_IS_WHOLE_WITHIN: Duration = Duration::from_millis(150);
const MOST_READ_AHEAD: usize = 64;
const NAMED: usize = 16;

type Opened = (Terminal, mpsc::UnboundedReceiver<TerminalEvent>);

struct Kept {
    end: FarEnd,
    begins: Option<oneshot::Sender<Result<(), String>>>,
    is_told: bool,
}

type Ends = Arc<Mutex<HashMap<TerminalId, Kept>>>;

fn held(ends: &Ends) -> MutexGuard<'_, HashMap<TerminalId, Kept>> {
    ends.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Order {
    Say(ToHost),
    Write(StoreAsk, Answer),
}

pub struct Link {
    orders: mpsc::UnboundedSender<Order>,
    ends: Ends,
    trouble: watch::Receiver<Option<String>>,
    ledger: watch::Receiver<LedgerIs>,
    tells_ledger: watch::Sender<LedgerIs>,
    missed: watch::Receiver<u64>,
    outage: watch::Receiver<Option<StoreTrouble>>,
    here: Option<Arrives>,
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
            flushes,
            lost,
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

struct Holder {
    place: Place,
    program: PathBuf,
    window: WindowId,
    ends: Ends,
    given: mpsc::UnboundedReceiver<Order>,
    flushed: mpsc::UnboundedReceiver<oneshot::Sender<bool>>,
    tells: watch::Sender<Option<String>>,
    speech: Speech,
    is_back: bool,
}

enum Left {
    ByUs,
    ByTheHost,
}

async fn reads(mut from: OwnedReadHalf, to: mpsc::Sender<ToWindow>) {
    while let Ok(Some(frame)) = Frame::read(&mut from).await {
        match ToWindow::read(&frame) {
            Ok(Some(said)) => {
                if to.send(said).await.is_err() {
                    return;
                }
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(%error, "the host said what this window cannot read"),
        }
    }
}

impl Holder {
    async fn holds(mut self) {
        let mut pause = FIRST_PAUSE;
        loop {
            let hello = Hello {
                protocol: PROTOCOL,
                build: BUILD.to_owned(),
                window: self.window,
                number: String::new(),
            };
            let error = match enter(&self.place, &self.program, hello).await {
                Ok((stream, welcome)) => match self.talks(stream, welcome).await {
                    Ok(Left::ByUs) => return,
                    Ok(Left::ByTheHost) => {
                        pause = FIRST_PAUSE;
                        "the connection to the host broke".to_owned()
                    }
                    Err(error) => error.to_string(),
                },
                Err(error) => error.to_string(),
            };
            tracing::warn!(%error, "the host is not there");
            self.tells.send_replace(Some(error));
            sleep(pause).await;
            pause = (pause * 2).min(LONGEST_PAUSE);
        }
    }

    async fn talks(&mut self, stream: UnixStream, welcome: Welcome) -> io::Result<Left> {
        let (from, mut to) = stream.into_split();
        let (tell, mut told) = mpsc::channel(MOST_READ_AHEAD);
        let reading = tokio::spawn(reads(from, tell));
        self.tells.send_replace(None);
        if std::mem::replace(&mut self.is_back, true) {
            self.speech.missed(1);
        }
        for said in self.speech.begins_again(&welcome) {
            says(&mut to, &said).await?;
        }
        for terminal in self.still_there(&welcome) {
            says(&mut to, &ToHost::Attach(terminal)).await?;
        }
        let left = loop {
            let is_waiting = self.is_a_frame_held_back();
            tokio::select! {
                said = told.recv() => match said {
                    Some(said) => self.hears(said),
                    None => break Left::ByTheHost,
                },
                order = self.given.recv() => match order {
                    Some(Order::Say(order)) => {
                        if self.fits(&order) {
                            self.notes(&order);
                            says(&mut to, &order).await?;
                        }
                    }
                    Some(Order::Write(ask, answer)) => {
                        let ask = self.speech.asks(ask, answer);
                        says(&mut to, &ask).await?;
                    }
                    None => break Left::ByUs,
                },
                Some(answer) = self.flushed.recv() => {
                    for said in self.speech.flushes(answer) {
                        says(&mut to, &said).await?;
                    }
                }
                event = self.speech.leaves() => {
                    let letter = event.and_then(|event| self.speech.letter(&event));
                    if let Some(letter) = letter {
                        says(&mut to, &letter).await?;
                    }
                }
                () = sleep(A_FRAME_IS_WHOLE_WITHIN), if is_waiting => self.shows_held_frames(),
            }
        };
        reading.abort();
        Ok(left)
    }

    fn still_there(&self, welcome: &Welcome) -> Vec<TerminalId> {
        let mut ends = held(&self.ends);
        let is_there = |id: &TerminalId| welcome.terminals.iter().any(|seen| seen.terminal == *id);
        let gone: Vec<TerminalId> = ends
            .iter()
            .filter(|(id, kept)| kept.is_told && !is_there(id))
            .map(|(id, _)| *id)
            .collect();
        for id in gone {
            if let Some(kept) = ends.remove(&id) {
                kept.ends_because("the host ended");
            }
        }
        let told = ends.iter().filter(|(_, kept)| kept.is_told);
        told.map(|(id, _)| *id).collect()
    }

    fn fits(&self, order: &ToHost) -> bool {
        let ToHost::Input(terminal, bytes) = order else {
            return true;
        };
        let is_short = bytes.len() + NAMED < LONGEST_FROM_A_WINDOW;
        if !is_short && let Some(kept) = held(&self.ends).get(terminal) {
            kept.end.was_not_given(bytes.len() as u64);
        }
        is_short
    }

    fn notes(&self, order: &ToHost) {
        let mut ends = held(&self.ends);
        match order {
            ToHost::Spawn(spawn) => {
                if let Some(kept) = ends.get_mut(&spawn.terminal) {
                    kept.is_told = true;
                }
            }
            ToHost::Detach(terminal) => {
                ends.remove(terminal);
            }
            _ => {}
        }
    }

    fn is_a_frame_held_back(&self) -> bool {
        held(&self.ends)
            .values()
            .any(|kept| kept.end.holds_a_frame_back())
    }

    fn shows_held_frames(&self) {
        for kept in held(&self.ends).values() {
            if kept.end.holds_a_frame_back() {
                kept.end.shows_the_frame();
            }
        }
    }

    fn hears(&mut self, said: ToWindow) {
        let mut ends = held(&self.ends);
        match said {
            ToWindow::Snapshot(shown, ansi) => {
                if let Some(kept) = ends.get_mut(&shown.terminal) {
                    kept.end.shows(shown.size.into(), shown.title, &ansi);
                    if let Some(begins) = kept.begins.take() {
                        let _ = begins.send(Ok(()));
                    }
                }
            }
            ToWindow::Output(terminal, _, bytes) => {
                if let Some(kept) = ends.get(&terminal) {
                    kept.end.output(&bytes);
                }
            }
            ToWindow::Exited(terminal, end) => {
                if let Some(kept) = ends.get(&terminal) {
                    kept.end.ended(end.code, end.signal);
                }
            }
            ToWindow::Refused(refusal) if refusal.event.is_some() => {
                self.speech.hears(ToWindow::Refused(refusal));
            }
            ToWindow::Refused(refusal) => {
                let refused = refusal.terminal.and_then(|terminal| ends.remove(&terminal));
                match refused {
                    Some(kept) => kept.ends_because(&refusal.why),
                    None => {
                        let why = &refusal.why;
                        tracing::warn!(%why, "the host refused");
                    }
                }
            }
            ToWindow::NotTyped(terminal, bytes) => {
                if let Some(kept) = ends.get(&terminal) {
                    kept.end.was_not_given(bytes);
                }
            }
            ToWindow::Challenge(_) | ToWindow::Welcome(_) | ToWindow::Leaving(..) => {}
            other => self.speech.hears(other),
        }
    }
}

impl Kept {
    fn ends_because(self, why: &str) {
        match self.begins {
            Some(begins) => drop(begins.send(Err(why.to_owned()))),
            None => self.end.ended(None, None),
        }
    }
}

async fn says(to: &mut (impl tokio::io::AsyncWrite + Unpin), order: &ToHost) -> io::Result<()> {
    let frame = order.frame().map_err(io::Error::other)?;
    to.write_all(&frame.bytes()?).await
}
