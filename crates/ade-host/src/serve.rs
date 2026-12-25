use std::io;
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Bridge;
use ade_core::EventBus;
use ade_forge::Doors;
use ade_project::Approvals;
use tokio::io::{AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::time::{MissedTickBehavior, interval, timeout};

use crate::awake::{MacDoor, Need, keeps_awake, who_needs_more, who_works};
use crate::clerk::{Clerk, Errand};
use crate::copies::knows_the_trusted_folders;
use crate::door::Door;
use crate::falls::Fell;
use crate::frame::{Frame, LONGEST_FROM_A_WINDOW};
use crate::greeting::is_met;
use crate::guests::Guests;
use crate::lock::Lock;
use crate::outbox::{Next, Outbox};
use crate::place::Place;
use crate::queue::{Grounds, Probe};
use crate::seats::Seats;
use crate::servers::on_this_mac;
use crate::stop::end_all;
use crate::tools::FarTools;
use crate::windows::Windows;
use crate::wire::{Hello, Leaves, LedgerIs, PROTOCOL, Refusal, ToHost, ToWindow, Welcome, When};

pub const BUILD: &str = env!("CARGO_PKG_VERSION");
const LAST_WORDS: Duration = Duration::from_secs(1);
const LOOKS_EVERY: Duration = Duration::from_secs(2);
const NOT_HERE: &str = "this terminal is not here";
const OTHER_PROTOCOL: &str = "this host speaks another protocol";

struct Host {
    seats: Arc<Seats>,
    clerk: Clerk,
    tools: Arc<FarTools>,
    known: Arc<Windows>,
    windows: watch::Sender<usize>,
    wants_to_stop: watch::Sender<Option<When>>,
    everyone: watch::Sender<Option<(Leaves, usize)>>,
    fell: Option<Fell>,
    guests: Option<Arc<Guests>>,
}

pub async fn run(
    place: &Place,
    lock: Option<Lock>,
    bus: EventBus,
    idle: Duration,
    is_ready: impl FnOnce(),
) -> io::Result<()> {
    let feels = Arc::new(ade_bridge::reaches_claude);
    run_feeling(place, lock, bus, idle, is_ready, feels, on_this_mac()).await
}

pub async fn run_feeling(
    place: &Place,
    lock: Option<Lock>,
    bus: EventBus,
    idle: Duration,
    is_ready: impl FnOnce(),
    feels: Probe,
    doors: Arc<dyn Doors>,
) -> io::Result<()> {
    knows_the_trusted_folders(&place.data);
    let tools = Arc::<FarTools>::default();
    let bridge = match &place.store {
        Some(_) => Some(stands_at_its_socket(place, &bus, Arc::clone(&tools)).await?),
        None => None,
    };
    let seats = Arc::<Seats>::default();
    let need = watch::Sender::new(Need::default());
    let there = Arc::clone(&seats);
    let works = who_works(&bus, move |session| there.has_lost_its_agent(session));
    let needs = who_needs_more(works, need.subscribe());
    let awake = keeps_awake(needs, MacDoor::default());
    let mut door = Door::opens(place, lock)?;
    let windows = watch::Sender::new(0);
    let grounds = bridge.as_ref().map(|bridge| Grounds {
        seats: Arc::clone(&seats),
        checks: bridge.own_checks(),
        halts: bridge.halts(),
        hooks: bridge.installer(),
        approvals: Approvals::at(&place.data),
        outfit: place.outfit(),
        windows: windows.subscribe(),
        stands: awake.stands.clone(),
        need: need.clone(),
        feels,
        data: place.data.clone(),
        doors: Arc::clone(&doors),
    });
    let fell = bridge
        .as_ref()
        .map(|it| Fell::with(it.falls(), windows.subscribe()));
    let clerk = Clerk::sits_down(bus.clone(), place.store.clone(), grounds);
    let guests = bridge.as_ref().map(|bridge| {
        let seats = Arc::clone(&seats);
        Guests::sit_down(&bus, bridge, &place.data, seats, clerk.errands())
    });
    let host = Arc::new(Host {
        seats,
        clerk,
        guests,
        tools,
        known: Arc::new(Windows::on(bus)),
        windows,
        wants_to_stop: watch::Sender::new(None),
        everyone: watch::Sender::new(None),
        fell,
    });
    let mut told = [
        signal(SignalKind::terminate())?,
        signal(SignalKind::interrupt())?,
        signal(SignalKind::hangup())?,
    ];
    let [asked, ended, hung] = &mut told;
    let mut looks = interval(LOOKS_EVERY);
    looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    is_ready();
    let (is_told, is_idle) = (host.is_told_to_stop(), host.is_idle_for(idle));
    let (mut is_told, mut is_idle) = (pin!(is_told), pin!(is_idle));
    let why = loop {
        tokio::select! {
            stream = door.comes() => {
                tokio::spawn(lets_in(Arc::clone(&host), stream));
            }
            _ = looks.tick() => {
                door.stands_again();
                host.seats.forgets_the_gone();
            }
            () = &mut is_told => break Leaves::Stopped,
            () = &mut is_idle => break Leaves::Idle,
            _ = asked.recv() => break Leaves::Stopped,
            _ = ended.recv() => break Leaves::Stopped,
            _ = hung.recv() => break Leaves::Stopped,
        }
    };
    let lock = door.closes();
    host.clerk.lets_the_queue_rest().await;
    let guests = match &host.guests {
        Some(guests) => guests.all_leave().await,
        None => 0,
    };
    let stopped = guests + end_all(&host.seats).await;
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

async fn lets_in(host: Arc<Host>, mut stream: UnixStream) {
    let hello = match is_met(&mut stream, host.seats.sessions()).await {
        Ok(hello) => hello,
        Err(refused) => {
            tracing::warn!(%refused, "who knocked at the host is not let in");
            return turns_away(stream, refused).await;
        }
    };
    host.windows.send_modify(|count| *count += 1);
    serve(&host, hello, stream).await;
    host.windows.send_modify(|count| *count -= 1);
}

impl Host {
    fn has_nobody(&self) -> bool {
        let guests = self.guests.as_ref();
        self.seats.live().is_empty() && guests.is_none_or(|guests| guests.is_empty())
    }

    async fn is_told_to_stop(&self) {
        let mut wants = self.wants_to_stop.subscribe();
        loop {
            let changed = self.seats.changes.notified();
            let now = *wants.borrow_and_update();
            match now {
                Some(When::Now) => return,
                Some(When::WhenIdle) if self.has_nobody() => return,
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
            let is_empty = *windows.borrow_and_update() == 0 && !self.seats.is_anybody_left();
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

    fn welcome(&self, heard: u64, refused: Vec<u64>, ledger: LedgerIs) -> ToWindow {
        ToWindow::Welcome(Welcome {
            protocol: PROTOCOL,
            build: BUILD.to_owned(),
            pid: std::process::id(),
            terminals: self.seats.seen(),
            heard,
            refused,
            ledger,
            leaves_somebody: self.seats.leaves_somebody(),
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
            ToHost::TellTheLiving => {
                let errand = Errand::Living(Arc::clone(outbox), Arc::clone(&self.known));
                self.clerk.takes(errand);
            }
            ToHost::LendTools => self.tools.are_lent_by(outbox),
            ToHost::ToolAnswer(call, answer) => self.tools.hear(call, answer, outbox),
            ToHost::Reopen => self.clerk.takes(Errand::Reopens),
            ToHost::Queue(ask) => self.clerk.takes(Errand::Asks(ask, Arc::clone(outbox))),
            ToHost::Outfit(outfit) => self.clerk.takes(Errand::Wears(outfit)),
            ToHost::Spawn(spawn) => {
                if let Err(why) = self.seats.begins(&spawn, Some(outbox)) {
                    refuses(Some(spawn.terminal), None, why);
                }
            }
            ToHost::Attach(terminal) => match self.seats.seat(terminal) {
                Some(seat) => seat.is_watched_by(outbox),
                None => refuses(Some(terminal), None, NOT_HERE.to_owned()),
            },
            ToHost::Detach(terminal) => self.seats.leaves(terminal, outbox),
            ToHost::Input(terminal, bytes) => {
                let count = bytes.len() as u64;
                if let Some(seat) = self.seats.seat(terminal)
                    && !seat.types_for_the_person(bytes)
                    && seat.is_live()
                {
                    outbox.say(ToWindow::NotTyped(terminal, count));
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
            ToHost::End(terminal) => self.seats.ends(terminal),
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
    let falls = async {
        if let Some(fell) = &host.fell {
            fell.is_told_to(&outbox).await;
        }
        std::future::pending::<()>().await;
    };
    let ledger = host.clerk.ledger();
    host.known
        .welcomes(who.window, &outbox, ledger, |heard, refused, ledger| {
            host.welcome(heard, refused, ledger)
        });
    tokio::select! {
        () = hears(host, &who, reads, &outbox) => {}
        _ = says(host, writes, &outbox) => {}
        () = leaves => {}
        () = falls => {}
        () = outbox.lets_go() => {}
    }
    host.known.goes(who.window, &outbox);
    host.tools.are_taken_back_by(&outbox);
    host.seats.is_left_by(&outbox);
}
