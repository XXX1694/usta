use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Tools;
use ade_core::{DraftRefused, QueueAsk, StoreAsk, StoreTrouble, TerminalId, WindowId};
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::sleep;

use super::ends::{Ends, held};
use super::lent::Lent;
use super::queue::Queue;
use super::speech::{Answer, Speech};
use super::there::There;
use super::unsaid::Unsaid;
use crate::frame::{Frame, LONGEST_TYPED};
use crate::place::Place;
use crate::serve::BUILD;
use crate::start::{StartError, enter};
use crate::wire::{Hello, Outfit, PROTOCOL, Spawn, ToHost, ToWindow, Welcome, When};

const FIRST_PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(5);
const A_FRAME_IS_WHOLE_WITHIN: Duration = Duration::from_millis(150);
const MOST_READ_AHEAD: usize = 64;
const LOOKS_AGAIN_AFTER: Duration = Duration::from_secs(5);
pub(super) const LOOKS: u8 = 3;

pub(super) enum Order {
    Say(ToHost),
    Write(StoreAsk, Answer),
    Lend(Arc<dyn Tools>),
    StopAll(oneshot::Sender<()>),
    Wear(Outfit),
    Queue(QueueAsk, oneshot::Sender<Result<(), DraftRefused>>),
    IsEarlier,
    LetGo,
}

pub(super) struct Holder {
    pub(super) place: Place,
    pub(super) program: PathBuf,
    pub(super) window: WindowId,
    pub(super) ends: Ends,
    pub(super) given: mpsc::UnboundedReceiver<Order>,
    pub(super) flushed: mpsc::UnboundedReceiver<oneshot::Sender<bool>>,
    pub(super) tells: watch::Sender<Option<String>>,
    pub(super) tells_there: watch::Sender<Option<There>>,
    pub(super) speech: Speech,
    pub(super) lent: Lent,
    pub(super) is_back: bool,
    pub(super) stops: Option<oneshot::Sender<()>>,
    pub(super) was_renewed: bool,
    pub(super) is_earlier: bool,
    pub(super) looks_left: u8,
    pub(super) unsaid: Unsaid,
    pub(super) queue: Queue,
}

enum Left {
    ByUs,
    ByTheHost,
    ToLookAgain,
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
            let mut trouble = StoreTrouble::HostIsSilent;
            let error = match enter(&self.place, &self.program, hello).await {
                Ok((stream, welcome)) if self.may_be_renewed(&welcome) => {
                    drop(stream);
                    self.renews(&welcome).await;
                    continue;
                }
                Ok((_, welcome)) if welcome.protocol.major != PROTOCOL.major => {
                    in_vain = 0;
                    self.speaks_otherwise(&welcome)
                }
                Ok((stream, welcome)) => {
                    in_vain = 0;
                    match self.talks(stream, welcome).await {
                        Ok(Left::ByUs) => return,
                        Ok(Left::ToLookAgain) => {
                            self.looks_left = self.looks_left.saturating_sub(1);
                            continue;
                        }
                        Ok(Left::ByTheHost) => {
                            pause = FIRST_PAUSE;
                            if self.is_earlier {
                                self.speech.waits_for_another();
                            }
                            "the connection to the host broke".to_owned()
                        }
                        Err(error) => error.to_string(),
                    }
                }
                Err(StartError::Stranger) => {
                    trouble = StoreTrouble::HostIsForeign;
                    StartError::Stranger.to_string()
                }
                Err(error) => error.to_string(),
            };
            if self.stops.take().is_some() {
                return;
            }
            tracing::warn!(%error, "the host is not there");
            in_vain += 1;
            self.was_tried(in_vain, trouble, &error);
            self.tells.send_replace(Some(error));
            if !self.waits(pause).await {
                return;
            }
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
        self.tells_there
            .send_replace(Some(There::told_by(&welcome)));
        for said in self.speech.begins_again(&welcome) {
            says(&mut to, &said).await?;
        }
        if self.lent.is_so() {
            says(&mut to, &ToHost::LendTools).await?;
        }
        for terminal in self.still_there(&welcome) {
            says(&mut to, &ToHost::Attach(terminal)).await?;
        }
        for said in self.queue.again(&welcome.build) {
            says(&mut to, &said).await?;
        }
        for order in self.unsaid.again(&welcome) {
            if self.is_still_wanted(&order) {
                self.gives(&mut to, order).await?;
            }
        }
        let left = loop {
            let is_waiting = self.is_a_frame_held_back();
            let looks_again = self.looks_again(&welcome);
            tokio::select! {
                said = told.recv() => match said {
                    Some(ToWindow::Leaving(..)) if self.stops.is_some() => {
                        if let Some(stopped) = self.stops.take() {
                            let _ = stopped.send(());
                        }
                        break Left::ByUs;
                    }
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
                        let ask = self.speech.asks_a_host_of(&welcome.build, ask, answer);
                        if let Some(ask) = ask {
                            says(&mut to, &ask).await?;
                        }
                    }
                    Some(Order::StopAll(answer)) => {
                        self.stops = Some(answer);
                        says(&mut to, &ToHost::Stop(When::Now)).await?;
                    }
                    Some(Order::Wear(outfit)) => {
                        says(&mut to, &self.queue.wears(outfit)).await?;
                    }
                    Some(Order::Queue(ask, tell)) => {
                        if let Some(ask) = self.queue.asks(ask, tell, &welcome.build) {
                            says(&mut to, &ask).await?;
                        }
                    }
                    Some(Order::Lend(tools)) => {
                        says(&mut to, &self.lent.are(tools)).await?;
                    }
                    Some(Order::IsEarlier) => {
                        self.is_earlier = true;
                        self.looks_left = LOOKS;
                        break Left::ToLookAgain;
                    }
                    Some(Order::LetGo) | None => break Left::ByUs,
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
                () = sleep(LOOKS_AGAIN_AFTER), if looks_again && !is_waiting => {
                    break Left::ToLookAgain;
                }
            }
        };
        reading.abort();
        Ok(left)
    }

    fn still_there(&self, welcome: &Welcome) -> Vec<TerminalId> {
        let mut ends = held(&self.ends);
        let is_there = |id: &TerminalId| welcome.terminals.iter().any(|seen| seen.terminal == *id);
        let gone = ends
            .iter()
            .filter(|(id, kept)| kept.is_told && !is_there(id));
        let gone: Vec<TerminalId> = gone.map(|(id, _)| *id).collect();
        for id in gone {
            if let Some(kept) = ends.remove(&id) {
                kept.ends_because("the host ended");
            }
        }
        let told = ends.iter().filter(|(_, kept)| kept.is_told);
        told.map(|(id, _)| *id).collect()
    }

    async fn says_in_turn(&mut self, to: &mut OwnedWriteHalf, order: &ToHost) -> io::Result<()> {
        if matches!(order, ToHost::Input(..)) {
            for said in self.speech.waited() {
                says(to, &said).await?;
            }
        }
        says(to, order).await
    }

    async fn gives(&mut self, to: &mut OwnedWriteHalf, order: ToHost) -> io::Result<()> {
        self.unsaid.is_to_be_said(&order);
        if let Err(error) = self.says_in_turn(to, &order).await {
            self.was_not_said(order);
            return Err(error);
        }
        self.notes(&order);
        Ok(())
    }

    fn is_still_wanted(&self, order: &ToHost) -> bool {
        match order {
            ToHost::Spawn(Spawn { terminal, .. })
            | ToHost::Attach(terminal)
            | ToHost::Input(terminal, _) => held(&self.ends).contains_key(terminal),
            _ => true,
        }
    }

    pub(super) fn fits(&self, order: &ToHost) -> bool {
        let (terminal, bytes) = match order {
            ToHost::Input(terminal, bytes) => (terminal, bytes),
            ToHost::Palette(shades) => return !self.unsaid.was_told_of(shades),
            _ => return self.is_still_wanted(order),
        };
        let is_short = bytes.len() < LONGEST_TYPED;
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
                self.tells_there.send_modify(|there| {
                    if let Some(there) = there {
                        there.has_ended(terminal, end);
                    }
                });
                if let Some(kept) = ends.get(&terminal) {
                    if end.by_usta {
                        kept.end.was_let_go();
                    }
                    kept.end.ended(end.code, end.signal);
                }
            }
            ToWindow::Guests(count) => self.tells_there.send_modify(|there| {
                if let Some(there) = there {
                    there.guests = count;
                }
            }),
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
            ToWindow::Queued(request, refused) => self.queue.hears(request, refused),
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

async fn says(to: &mut (impl tokio::io::AsyncWrite + Unpin), order: &ToHost) -> io::Result<()> {
    let frame = order.frame().map_err(io::Error::other)?;
    to.write_all(&frame.bytes()?).await
}

#[cfg(test)]
mod tests;
