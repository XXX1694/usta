use std::collections::{BTreeSet, HashMap};
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_core::{SessionId, TerminalId, WindowId};
use ade_terminal::{FarEnd, FarOrder, SpawnOptions, Terminal, TerminalEvent};
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::sleep;

use crate::frame::{Frame, LONGEST_FROM_A_WINDOW};
use crate::place::Place;
use crate::serve::BUILD;
use crate::start::enter;
use crate::wire::{Hello, PROTOCOL, Shades, Spawn, ToHost, ToWindow, Welcome};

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

pub struct Link {
    orders: mpsc::UnboundedSender<ToHost>,
    ends: Ends,
    trouble: watch::Receiver<Option<String>>,
}

impl Link {
    pub fn begins(runtime: &Handle, place: Place, program: PathBuf, window: WindowId) -> Self {
        let (orders, given) = mpsc::unbounded_channel();
        let (tells, trouble) = watch::channel(None);
        let ends = Ends::default();
        let holder = Holder {
            place,
            program,
            window,
            ends: Arc::clone(&ends),
            given,
            tells,
            unsaid: Unsaid::default(),
        };
        runtime.spawn(holder.holds());
        Self {
            orders,
            ends,
            trouble,
        }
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
            orders.send(order).is_ok()
        });
        let (begins, begun) = oneshot::channel();
        let kept = Kept {
            end,
            begins: Some(begins),
            is_told: false,
        };
        held(&self.ends).insert(id, kept);
        let gone = || "the host is gone".to_owned();
        self.orders.send(ToHost::Spawn(spawn)).map_err(|_| gone())?;
        let mut waited_for = WaitedFor(Some((self.orders.clone(), id)));
        begun.await.map_err(|_| gone())??;
        waited_for.0 = None;
        Ok((terminal, events))
    }
}

struct WaitedFor(Option<(mpsc::UnboundedSender<ToHost>, TerminalId)>);

impl Drop for WaitedFor {
    fn drop(&mut self) {
        if let Some((orders, terminal)) = self.0.take() {
            let _ = orders.send(ToHost::End(terminal));
        }
    }
}

struct Holder {
    place: Place,
    program: PathBuf,
    window: WindowId,
    ends: Ends,
    given: mpsc::UnboundedReceiver<ToHost>,
    tells: watch::Sender<Option<String>>,
    unsaid: Unsaid,
}

#[derive(Default)]
struct Unsaid {
    order: Option<ToHost>,
    ended: BTreeSet<TerminalId>,
    palette: Option<Shades>,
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
        for terminal in self.still_there(&welcome) {
            says(&mut to, &ToHost::Attach(terminal)).await?;
        }
        for order in self.said_again(&welcome) {
            self.gives(&mut to, order).await?;
        }
        let left = loop {
            let is_waiting = self.is_a_frame_held_back();
            tokio::select! {
                said = told.recv() => match said {
                    Some(said) => self.hears(said),
                    None => break Left::ByTheHost,
                },
                order = self.given.recv() => match order {
                    Some(order) if self.fits(&order) => {
                        self.gives(&mut to, order).await?;
                    }
                    Some(_) => {}
                    None => break Left::ByUs,
                },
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

    fn said_again(&mut self, welcome: &Welcome) -> Vec<ToHost> {
        let live = welcome.terminals.iter().filter(|seen| seen.ended.is_none());
        let live: BTreeSet<TerminalId> = live.map(|seen| seen.terminal).collect();
        self.unsaid.ended.retain(|terminal| live.contains(terminal));
        let palette = self.unsaid.palette.map(ToHost::Palette);
        let ended = self.unsaid.ended.iter().copied().map(ToHost::End);
        palette
            .into_iter()
            .chain(ended)
            .chain(self.unsaid.order.take())
            .collect()
    }

    async fn gives(&mut self, to: &mut OwnedWriteHalf, order: ToHost) -> io::Result<()> {
        match &order {
            ToHost::End(terminal) => {
                self.unsaid.ended.insert(*terminal);
            }
            ToHost::Palette(shades) => self.unsaid.palette = Some(*shades),
            _ => {}
        }
        if let Err(error) = says(to, &order).await {
            self.was_not_said(order);
            return Err(error);
        }
        self.notes(&order);
        Ok(())
    }

    fn was_not_said(&mut self, order: ToHost) {
        match &order {
            ToHost::Input(terminal, bytes) => {
                if let Some(kept) = held(&self.ends).get(terminal) {
                    kept.end.was_not_given(bytes.len() as u64);
                }
            }
            ToHost::Spawn(_) | ToHost::Resize(..) => self.unsaid.order = Some(order),
            _ => {}
        }
    }

    fn fits(&self, order: &ToHost) -> bool {
        if let ToHost::Palette(shades) = order {
            return self.unsaid.palette.as_ref() != Some(shades);
        }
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

    fn hears(&self, said: ToWindow) {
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
            ToWindow::Challenge(_)
            | ToWindow::Welcome(_)
            | ToWindow::Event(_)
            | ToWindow::Lagged(_)
            | ToWindow::Heard(_)
            | ToWindow::Written(..)
            | ToWindow::Ledger(_)
            | ToWindow::Leaving(..) => {}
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

#[cfg(test)]
mod tests;
