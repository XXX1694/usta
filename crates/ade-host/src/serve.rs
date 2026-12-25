use std::io;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Bridge;
use ade_core::EventBus;
use tokio::io::{AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use crate::caller::{Caller, Stranger};
use crate::clerk::{Clerk, Errand};
use crate::door::Door;
use crate::frame::Frame;
use crate::letters::LONGEST_EVENT;
use crate::lock::Lock;
use crate::outbox::{Next, Outbox};
use crate::place::Place;
use crate::seats::Seats;
use crate::stop::{end_all, end_one};
use crate::tools::FarTools;
use crate::windows::Windows;
use crate::wire::{Hello, Leaves, LedgerIs, PROTOCOL, Refusal, ToHost, ToWindow, Welcome, When};

pub const BUILD: &str = env!("CARGO_PKG_VERSION");
const LAST_WORDS: Duration = Duration::from_secs(1);
const SAYS_HELLO_WITHIN: Duration = Duration::from_secs(5);
const LONGEST_HELLO: usize = 64 * 1024;
const LONGEST_FROM_A_WINDOW: usize = 2 * LONGEST_EVENT;
const NO_HELLO: &str = "say hello first";
const NOT_HERE: &str = "this terminal is not here";
const OTHER_PROTOCOL: &str = "this host speaks another protocol";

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
    lock: Option<Lock>,
    bus: EventBus,
    idle: Duration,
    is_ready: impl FnOnce(),
) -> io::Result<()> {
    let tools = Arc::<FarTools>::default();
    let bridge = match &place.store {
        Some(_) => Some(stands_at_its_socket(place, &bus, Arc::clone(&tools)).await?),
        None => None,
    };
    let mut door = Door::opens(place, lock)?;
    let host = Arc::new(Host {
        seats: Seats::default(),
        clerk: Clerk::sits_down(bus.clone(), place.store.clone()),
        tools,
        known: Windows::on(bus),
        windows: watch::Sender::new(0),
        wants_to_stop: watch::Sender::new(None),
        everyone: watch::Sender::new(None),
    });
    let mut told = [
        signal(SignalKind::terminate())?,
        signal(SignalKind::interrupt())?,
        signal(SignalKind::hangup())?,
    ];
    let [asked, ended, hung] = &mut told;
    is_ready();
    let why = loop {
        tokio::select! {
            stream = door.comes() => {
                tokio::spawn(lets_in(Arc::clone(&host), stream));
            }
            () = host.is_told_to_stop() => break Leaves::Stopped,
            () = host.is_idle_for(idle) => break Leaves::Idle,
            _ = asked.recv() => break Leaves::Stopped,
            _ = ended.recv() => break Leaves::Stopped,
            _ = hung.recv() => break Leaves::Stopped,
        }
    };
    let lock = door.closes();
    let stopped = end_all(&host.seats).await;
    if let Some(bridge) = bridge {
        bridge.ending().settles().await;
    }
    host.clerk.finishes().await;
    host.everyone.send_replace(Some((why, stopped)));
    let mut windows = host.windows.subscribe();
    let _ = timeout(LAST_WORDS, windows.wait_for(|count| *count == 0)).await;
    drop(lock);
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

fn refusal(why: impl ToString) -> ToWindow {
    ToWindow::Refused(Refusal {
        terminal: None,
        event: None,
        why: why.to_string(),
    })
}

async fn turns_away(mut stream: UnixStream, why: impl ToString) {
    let said = refusal(why)
        .frame()
        .ok()
        .and_then(|frame| frame.bytes().ok());
    if let Some(said) = said {
        let _ = timeout(LAST_WORDS, stream.write_all(&said)).await;
    }
}

async fn greeting(stream: &mut UnixStream) -> Result<Hello, &'static str> {
    let first = timeout(SAYS_HELLO_WITHIN, Frame::read_up_to(stream, LONGEST_HELLO)).await;
    let first = first
        .map_err(|_| NO_HELLO)?
        .ok()
        .flatten()
        .ok_or(NO_HELLO)?;
    match ToHost::read(&first) {
        Ok(Some(ToHost::Hello(hello))) => Ok(hello),
        _ => Err(NO_HELLO),
    }
}

async fn lets_in(host: Arc<Host>, mut stream: UnixStream) {
    let caller = Caller::of(&stream);
    let sessions = host.seats.sessions();
    let looked = spawn_blocking(move || caller?.may_speak(&sessions)).await;
    if let Err(refused) = looked.unwrap_or(Err(Stranger::Gone)) {
        tracing::warn!(%refused, "who knocked at the host is not let in");
        return turns_away(stream, refused).await;
    }
    let hello = match greeting(&mut stream).await {
        Ok(hello) => hello,
        Err(why) => return turns_away(stream, why).await,
    };
    host.windows.send_modify(|count| *count += 1);
    serve(&host, hello, stream).await;
    host.windows.send_modify(|count| *count -= 1);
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

    fn does(&self, said: ToHost, who: &Hello, outbox: &Arc<Outbox>) {
        let refuses = |terminal, event, why: String| {
            outbox.say(ToWindow::Refused(Refusal {
                terminal,
                event,
                why,
            }));
        };
        if who.protocol.major != PROTOCOL.major && !said.is_understood_for_ever() {
            return refuses(None, None, OTHER_PROTOCOL.to_owned());
        }
        match said {
            ToHost::Hello(_) => refuses(None, None, "hello was said".to_owned()),
            ToHost::Publish(number, event) => {
                let window = Some(who.window);
                match self.known.says(window, number, &event, &self.clerk) {
                    Ok(heard) => outbox.say(ToWindow::Heard(heard)),
                    Err(why) => refuses(None, Some(number), why.to_owned()),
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
                    refuses(Some(spawn.terminal), None, why);
                }
            }
            ToHost::Attach(terminal) => match self.seats.seat(terminal) {
                Some(seat) => seat.is_watched_by(outbox),
                None => refuses(Some(terminal), None, NOT_HERE.to_owned()),
            },
            ToHost::Detach(terminal) => self.seats.leaves(terminal, outbox),
            ToHost::Input(terminal, bytes) => {
                if let Some(seat) = self.seats.seat(terminal)
                    && !seat.writes(bytes)
                    && seat.is_live()
                {
                    tracing::warn!("a program does not read what is typed");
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

async fn hears(host: &Host, who: &Hello, reads: OwnedReadHalf, outbox: &Arc<Outbox>) {
    let mut reads = BufReader::new(reads);
    loop {
        let frame = match Frame::read_up_to(&mut reads, LONGEST_FROM_A_WINDOW).await {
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
            Err(error) => outbox.say(refusal(error)),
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

async fn serve(host: &Host, who: Hello, stream: UnixStream) {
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
    let ledger = host.clerk.ledger();
    host.known
        .welcomes(who.window, &outbox, ledger, |heard, ledger| {
            host.welcome(heard, ledger)
        });
    tokio::select! {
        () = hears(host, &who, reads, &outbox) => {}
        _ = says(host, writes, &outbox) => {}
        () = leaves => {}
        () = outbox.lets_go() => {}
    }
    host.known.goes(who.window, &outbox);
    host.tools.are_taken_back_by(&outbox);
    host.seats.is_left_by(&outbox);
}
