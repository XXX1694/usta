mod comes;
mod lamp;
mod rests;

use std::io;
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Bridge;
use ade_core::EventBus;
use ade_project::Approvals;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::time::{MissedTickBehavior, interval, timeout};

use crate::awake::{Need, keeps_this_mac_awake, who_needs_more, who_works};
use crate::clerk::{Clerk, Errand};
use crate::copies::knows_the_trusted_folders;
use crate::door::Door;
use crate::falls::Fell;
use crate::guests::Guests;
use crate::lamp::calls_the_roll;
use crate::lock::Lock;
use crate::outbox::Outbox;
use crate::phone::Phone;
use crate::place::Place;
use crate::queue::Grounds;
use crate::seats::Seats;
use crate::servers::Mac;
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
    run_feeling(place, lock, bus, idle, is_ready, Mac::itself()).await
}

pub async fn run_feeling(
    place: &Place,
    lock: Option<Lock>,
    bus: EventBus,
    idle: Duration,
    is_ready: impl FnOnce(),
    mac: Mac,
) -> io::Result<()> {
    let Mac {
        feels,
        doors,
        room,
        lid,
        lamp,
    } = mac;
    knows_the_trusted_folders(&place.data);
    let tools = Arc::<FarTools>::default();
    let bridge = match &place.store {
        Some(_) => Some(stands_at_its_socket(place, &bus, Arc::clone(&tools)).await?),
        None => None,
    };
    let seats = Arc::<Seats>::default();
    let need = watch::Sender::new(Need::default());
    let phone = Phone::beside(&bus, &seats);
    let there = Arc::clone(&seats);
    let works = who_works(&bus, move |session| there.has_lost_its_agent(session));
    let needs = who_needs_more(works, need.subscribe());
    let needs = who_needs_more(needs, phone.need.clone());
    let (awake, lid_closed) = keeps_this_mac_awake(needs, lid, &place.folder);
    let mut door = Door::opens(place, lock)?;
    let (windows, lamp_wanted) = (watch::Sender::new(0), watch::Sender::new(false));
    let rolls = lamp.as_ref().map(|_| {
        let there = Arc::clone(&seats);
        calls_the_roll(&bus, move |session| there.has_lost_its_agent(session))
    });
    let grounds = bridge.as_ref().map(|bridge| Grounds {
        seats: Arc::clone(&seats),
        checks: bridge.own_checks(),
        halts: bridge.halts(),
        recalls: bridge.recalls(),
        hooks: bridge.installer(),
        approvals: Approvals::at(&place.data),
        outfit: place.outfit(),
        windows: windows.subscribe(),
        stands: awake.stands.clone(),
        need: need.clone(),
        lid_closed,
        lamp: lamp_wanted.clone(),
        feels,
        room,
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
    let lit = lamp
        .zip(rolls)
        .map(|(lamp, rolls)| lamp::keeps(Arc::clone(&host), lamp, rolls, lamp_wanted.subscribe()));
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
                tokio::spawn(comes::lets_in(Arc::clone(&host), stream));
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
    drop((phone, lit));
    host.clerk.lets_the_queue_rest().await;
    host.lets_everyone_go();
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

impl Host {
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
            guests: self
                .guests
                .as_ref()
                .map_or(0, |guests| *guests.count().borrow()),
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
