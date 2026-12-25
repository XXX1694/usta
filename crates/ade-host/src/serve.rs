use std::io;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Bridge;
use ade_core::{EventBus, WindowId};
use tokio::io::{AsyncWriteExt as _, BufReader};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{UnixListener, UnixStream};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::time::timeout;

use crate::clerk::{Clerk, Errand};
use crate::frame::Frame;
use crate::outbox::{Next, Outbox};
use crate::place::Place;
use crate::seats::Seats;
use crate::stop::{end_all, end_one};
use crate::tools::FarTools;
use crate::windows::Windows;
use crate::wire::{Hello, Leaves, LedgerIs, PROTOCOL, Refusal, ToHost, ToWindow, Welcome, When};

pub const BUILD: &str = env!("CARGO_PKG_VERSION");
const LAST_WORDS: Duration = Duration::from_secs(1);

struct Host {
    seats: Seats,
    clerk: Clerk,
    tools: Arc<FarTools>,
    known: Windows,
    windows: watch::Sender<usize>,
    wants_to_stop: watch::Sender<Option<When>>,
    everyone: watch::Sender<Option<(Leaves, usize)>>,
}

pub async fn run(
    place: &Place,
    bus: EventBus,
    idle: Duration,
    is_ready: impl FnOnce(),
) -> io::Result<()> {
    let tools = Arc::<FarTools>::default();
    let bridge = match &place.store {
        Some(_) => Some(stands_at_its_socket(place, &bus, Arc::clone(&tools)).await?),
        None => None,
    };
    let _ = std::fs::remove_file(&place.socket);
    let listener = UnixListener::bind(&place.socket)?;
    ade_core::disk::close_socket(&place.socket)?;
    let host = Arc::new(Host {
        seats: Seats::default(),
        clerk: Clerk::sits_down(bus.clone(), place.store.clone()),
        tools,
        known: Windows::on(bus),
        windows: watch::Sender::new(0),
        wants_to_stop: watch::Sender::new(None),
        everyone: watch::Sender::new(None),
    });
    is_ready();
    let (mut asked, mut ended) = (
        signal(SignalKind::terminate())?,
        signal(SignalKind::interrupt())?,
    );
    let why = loop {
        tokio::select! {
            coming = listener.accept() => match coming {
                Ok((stream, _)) if is_ours(&stream) => {
                    host.windows.send_modify(|count| *count += 1);
                    tokio::spawn(serve(Arc::clone(&host), stream));
                }
                Ok(_) => tracing::warn!("somebody else knocked at the host"),
                Err(error) => {
                    tracing::warn!(%error, "a window could not be let in");
                    tokio::time::sleep(LAST_WORDS).await;
                }
            },
            () = host.is_told_to_stop() => break Leaves::Stopped,
            () = host.is_idle_for(idle) => break Leaves::Idle,
            _ = asked.recv() => break Leaves::Stopped,
            _ = ended.recv() => break Leaves::Stopped,
        }
    };
    drop(listener);
    let _ = std::fs::remove_file(&place.socket);
    let stopped = end_all(&host.seats).await;
    if let Some(bridge) = bridge {
        bridge.ending().settles().await;
    }
    host.clerk.finishes().await;
    host.everyone.send_replace(Some((why, stopped)));
    let mut windows = host.windows.subscribe();
    let _ = timeout(LAST_WORDS, windows.wait_for(|count| *count == 0)).await;
    Ok(())
}

async fn stands_at_its_socket(
    place: &Place,
    bus: &EventBus,
    tools: Arc<FarTools>,
) -> io::Result<Bridge> {
    let bridge = Bridge::start_at_a_socket(&place.bridge(), &place.data, bus.clone(), tools)
        .await
        .map_err(io::Error::other)?;
    bridge.address().announce()?;
    Ok(bridge)
}

fn is_ours(stream: &UnixStream) -> bool {
    let own = unsafe { libc::geteuid() };
    stream.peer_cred().is_ok_and(|peer| peer.uid() == own)
}

impl Host {
    async fn is_told_to_stop(&self) {
        let mut wants = self.wants_to_stop.subscribe();
        loop {
            let changed = self.seats.changes.notified();
            let now = *wants.borrow_and_update();
            match now {
                Some(When::Now) => return,
                Some(When::WhenIdle) if self.seats.live().is_empty() => return,
                _ => {}
            }
            tokio::select! {
                () = changed => {}
                _ = wants.changed() => {}
            }
        }
    }

    async fn is_idle_for(&self, idle: Duration) {
        let mut windows = self.windows.subscribe();
        loop {
            let changed = self.seats.changes.notified();
            let is_empty = *windows.borrow_and_update() == 0 && self.seats.live().is_empty();
            let anything = async {
                tokio::select! {
                    () = changed => {}
                    _ = windows.changed() => {}
                }
            };
            if !is_empty {
                anything.await;
            } else if timeout(idle, anything).await.is_err() {
                return;
            }
        }
    }

    fn welcome(&self, heard: u64, ledger: LedgerIs) -> ToWindow {
        ToWindow::Welcome(Welcome {
            protocol: PROTOCOL,
            build: BUILD.to_owned(),
            pid: std::process::id(),
            terminals: self.seats.seen(),
            heard,
            ledger,
        })
    }

    fn does(&self, said: ToHost, who: &mut Option<WindowId>, outbox: &Arc<Outbox>) {
        let refuses = |terminal, why: String| {
            outbox.say(ToWindow::Refused(Refusal { terminal, why }));
        };
        match said {
            ToHost::Hello(Hello {
                protocol, window, ..
            }) => {
                if protocol.major != PROTOCOL.major {
                    tracing::warn!("a window speaks another protocol");
                }
                *who = Some(window);
                let ledger = self.clerk.ledger();
                self.known
                    .welcomes(window, outbox, ledger, |heard, ledger| {
                        self.welcome(heard, ledger)
                    });
            }
            ToHost::Publish(number, event) => {
                let heard =
                    who.and_then(|window| self.known.says(window, number, &event, &self.clerk));
                match heard {
                    Some(heard) => outbox.say(ToWindow::Heard(heard)),
                    None => refuses(None, "say hello first".to_owned()),
                }
            }
            ToHost::Write(number, ask) => {
                let errand = Errand::Writes(number, ask, Arc::clone(outbox));
                self.clerk.takes(errand);
            }
            ToHost::TellTheLiving => self.clerk.takes(Errand::Living(Arc::clone(outbox))),
            ToHost::LendTools => self.tools.are_lent_by(outbox),
            ToHost::ToolAnswer(call, answer) => self.tools.hear(call, answer),
            ToHost::Reopen => self.clerk.takes(Errand::Reopens),
            ToHost::Spawn(spawn) => {
                if let Err(why) = self.seats.begins(&spawn, outbox) {
                    refuses(Some(spawn.terminal), why);
                }
            }
            ToHost::Attach(terminal) => match self.seats.seat(terminal) {
                Some(seat) => seat.shows(outbox),
                None => refuses(Some(terminal), "this terminal is not here".to_owned()),
            },
            ToHost::Detach(terminal) => self.seats.leaves(terminal, outbox),
            ToHost::Input(terminal, bytes) => {
                if let Some(seat) = self.seats.seat(terminal) {
                    seat.writes(bytes);
                }
            }
            ToHost::Resize(terminal, size) => {
                if let Some(seat) = self.seats.seat(terminal) {
                    seat.resizes(size.into(), outbox);
                }
            }
            ToHost::Palette(shades) => {
                for seat in self.seats.everyone() {
                    seat.wears(shades.into());
                }
            }
            ToHost::End(terminal) => {
                if let Some(seat) = self.seats.seat(terminal) {
                    tokio::spawn(end_one(seat));
                }
            }
            ToHost::Stop(when) => {
                self.wants_to_stop.send_replace(Some(when));
            }
        }
    }
}

async fn hears(
    host: &Host,
    reads: OwnedReadHalf,
    who: &mut Option<WindowId>,
    outbox: &Arc<Outbox>,
) {
    let mut reads = BufReader::new(reads);
    loop {
        let frame = match Frame::read(&mut reads).await {
            Ok(Some(frame)) => frame,
            Ok(None) => return,
            Err(error) => {
                tracing::warn!(%error, "a window stopped in the middle of a word");
                return;
            }
        };
        match ToHost::read(&frame) {
            Ok(Some(said)) => host.does(said, who, outbox),
            Ok(None) => {}
            Err(error) => outbox.say(ToWindow::Refused(Refusal {
                terminal: None,
                why: error.to_string(),
            })),
        }
    }
}

async fn says(host: &Host, mut writes: OwnedWriteHalf, outbox: &Arc<Outbox>) -> io::Result<()> {
    loop {
        let said = match outbox.comes().await {
            Next::Say(said) => said,
            Next::ShowAnew(terminal) => {
                match host.seats.seat(terminal) {
                    Some(seat) => seat.shows(outbox),
                    None => outbox.forgets(terminal),
                }
                continue;
            }
            Next::Nothing => return writes.shutdown().await,
        };
        let frame = said.frame().map_err(io::Error::other)?;
        writes.write_all(&frame.bytes()?).await?;
    }
}

async fn serve(host: Arc<Host>, stream: UnixStream) {
    let outbox = Arc::<Outbox>::default();
    let (reads, writes) = stream.into_split();
    let mut everyone = host.everyone.subscribe();
    let leaves = async {
        let told = everyone.wait_for(Option::is_some).await;
        if let Some((why, stopped)) = told.ok().and_then(|told| *told) {
            outbox.say(ToWindow::Leaving(why, stopped));
        }
        outbox.closes();
        std::future::pending::<()>().await;
    };
    let mut who = None;
    tokio::select! {
        () = hears(&host, reads, &mut who, &outbox) => {}
        _ = says(&host, writes, &outbox) => {}
        () = leaves => {}
    }
    if let Some(window) = who {
        host.known.goes(window, &outbox);
    }
    host.tools.are_taken_back_by(&outbox);
    host.seats.is_left_by(&outbox);
    host.windows.send_modify(|count| *count -= 1);
}
