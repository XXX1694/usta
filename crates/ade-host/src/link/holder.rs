use std::collections::HashMap;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_bridge::Tools;
use ade_core::{StoreAsk, TerminalId, WindowId};
use ade_terminal::FarEnd;
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::sleep;

use super::lent::Lent;
use super::speech::{Answer, Speech};
use super::unsaid::Unsaid;
use crate::frame::{Frame, LONGEST_FROM_A_WINDOW};
use crate::place::Place;
use crate::serve::BUILD;
use crate::start::enter;
use crate::wire::{Hello, PROTOCOL, Seen, Spawn, ToHost, ToWindow, Welcome, When};

const FIRST_PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(5);
const A_FRAME_IS_WHOLE_WITHIN: Duration = Duration::from_millis(150);
const MOST_READ_AHEAD: usize = 64;
const TRIES_BEFORE_A_REFUSAL: usize = 3;
const NAMED: usize = 16;

pub(super) struct Kept {
    pub(super) end: FarEnd,
    pub(super) begins: Option<oneshot::Sender<Result<(), String>>>,
    pub(super) is_told: bool,
}

pub(super) type Ends = Arc<Mutex<HashMap<TerminalId, Kept>>>;

pub(super) fn held(ends: &Ends) -> MutexGuard<'_, HashMap<TerminalId, Kept>> {
    ends.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) enum Order {
    Say(ToHost),
    Write(StoreAsk, Answer),
    Lend(Arc<dyn Tools>),
    StopAll(oneshot::Sender<()>),
}

pub(super) struct Holder {
    pub(super) place: Place,
    pub(super) program: PathBuf,
    pub(super) window: WindowId,
    pub(super) ends: Ends,
    pub(super) given: mpsc::UnboundedReceiver<Order>,
    pub(super) flushed: mpsc::UnboundedReceiver<oneshot::Sender<bool>>,
    pub(super) tells: watch::Sender<Option<String>>,
    pub(super) tells_there: watch::Sender<Vec<Seen>>,
    pub(super) speech: Speech,
    pub(super) lent: Lent,
    pub(super) is_back: bool,
    pub(super) stops: Option<oneshot::Sender<()>>,
    pub(super) unsaid: Unsaid,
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
    pub(super) async fn holds(mut self) {
        let mut pause = FIRST_PAUSE;
        let mut in_vain = 0;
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
                        (pause, in_vain) = (FIRST_PAUSE, 0);
                        "the connection to the host broke".to_owned()
                    }
                    Err(error) => error.to_string(),
                },
                Err(error) => error.to_string(),
            };
            if let Some(stopped) = self.stops.take() {
                let _ = stopped.send(());
                return;
            }
            tracing::warn!(%error, "the host is not there");
            in_vain += 1;
            if in_vain >= TRIES_BEFORE_A_REFUSAL {
                self.refuses_who_waits(&error);
            }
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
        let there = welcome.terminals.clone();
        self.tells_there.send_replace(there);
        for said in self.speech.begins_again(&welcome) {
            says(&mut to, &said).await?;
        }
        if self.lent.is_so() {
            says(&mut to, &ToHost::LendTools).await?;
        }
        for terminal in self.still_there(&welcome) {
            says(&mut to, &ToHost::Attach(terminal)).await?;
        }
        for order in self.unsaid.again(&welcome) {
            if self.is_still_wanted(&order) {
                self.gives(&mut to, order).await?;
            }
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
                            self.gives(&mut to, order).await?;
                        }
                    }
                    Some(Order::Write(ask, answer)) => {
                        let ask = self.speech.asks(ask, answer);
                        says(&mut to, &ask).await?;
                    }
                    Some(Order::StopAll(answer)) => {
                        self.stops = Some(answer);
                        says(&mut to, &ToHost::Stop(When::Now)).await?;
                    }
                    Some(Order::Lend(tools)) => {
                        says(&mut to, &self.lent.are(tools)).await?;
                    }
                    None => break Left::ByUs,
                },
                Some(answer) = self.flushed.recv() => {
                    for said in self.speech.flushes(answer) {
                        says(&mut to, &said).await?;
                    }
                }
                answer = self.lent.answers() => says(&mut to, &answer).await?,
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

    fn refuses_who_waits(&self, why: &str) {
        let mut ends = held(&self.ends);
        let waiting = ends.iter().filter(|(_, kept)| kept.begins.is_some());
        let waiting: Vec<TerminalId> = waiting.map(|(id, _)| *id).collect();
        for id in waiting {
            if let Some(kept) = ends.remove(&id) {
                kept.ends_because(why);
            }
        }
    }

    async fn gives(&mut self, to: &mut OwnedWriteHalf, order: ToHost) -> io::Result<()> {
        self.unsaid.is_to_be_said(&order);
        if let Err(error) = says(to, &order).await {
            self.was_not_said(order);
            return Err(error);
        }
        self.notes(&order);
        Ok(())
    }

    fn was_not_said(&mut self, order: ToHost) {
        if let ToHost::Input(terminal, bytes) = &order {
            if let Some(kept) = held(&self.ends).get(terminal) {
                kept.end.was_not_given(bytes.len() as u64);
            }
        } else {
            self.unsaid.keeps(order);
        }
    }

    fn is_still_wanted(&self, order: &ToHost) -> bool {
        match order {
            ToHost::Spawn(spawn) => held(&self.ends).contains_key(&spawn.terminal),
            _ => true,
        }
    }

    fn fits(&self, order: &ToHost) -> bool {
        let (terminal, bytes) = match order {
            ToHost::Input(terminal, bytes) => (terminal, bytes),
            ToHost::Palette(shades) => return !self.unsaid.was_told_of(shades),
            _ => return self.is_still_wanted(order),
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
            ToHost::Spawn(Spawn { terminal, .. }) | ToHost::Attach(terminal) => {
                if let Some(kept) = ends.get_mut(terminal) {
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
            ToWindow::ToolAsk(ask) => self.lent.asked(ask),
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

#[cfg(test)]
mod tests;
