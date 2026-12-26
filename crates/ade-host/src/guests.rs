use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use ade_acp::{Begins, Described, Lacks, Over, Talk, named, servers_in};
use ade_bridge::{Bridge, Forwarder, Speakers};
use ade_core::{
    AgentStatus, BusEvent, BusQueue, Cause, Environment, EventBus, GuestStart, GuestTrouble,
    GuestWish, SessionChange, SessionId, Trouble,
};
use ade_words::Told;
use tokio::sync::{mpsc, watch};
use tokio::time::{sleep, timeout};

use crate::clerk::Errand;
use crate::leaders::Leaders;
use crate::seats::Seats;
use crate::stop::end;

const SHELL_ANSWERS_WITHIN: Duration = Duration::from_secs(10);
const ALL_LEAVE_WITHIN: Duration = Duration::from_secs(4);
const LOOKS_ROUND_EVERY: Duration = Duration::from_secs(20);

fn held<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) struct Guests {
    speakers: Speakers,
    forwarder: Forwarder,
    home: PathBuf,
    seats: Arc<Seats>,
    errands: mpsc::UnboundedSender<Errand>,
    all: Mutex<HashMap<SessionId, Sits>>,
    count: watch::Sender<usize>,
}

struct Sits {
    talk: Arc<Talk>,
    is_leaving: bool,
    next: Option<Box<GuestStart>>,
}

impl Sits {
    fn leaves(&mut self) {
        self.is_leaving = true;
        self.talk.closes();
    }
}

struct Ground {
    session: SessionId,
    home: PathBuf,
    forwarder: Forwarder,
    seats: Arc<Seats>,
    leaders: Leaders,
}

fn is_about_guests(event: &BusEvent) -> bool {
    matches!(event, BusEvent::Guest(_) | BusEvent::SessionDeleted(_))
}

async fn hears(guests: Weak<Guests>, mut heard: BusQueue) {
    while let Some(event) = heard.recv().await {
        let Some(guests) = guests.upgrade() else {
            return;
        };
        match event {
            BusEvent::Guest(ask) => guests.does(ask.session, ask.wish.clone()),
            BusEvent::SessionDeleted(session) => guests.closes(session),
            _ => {}
        }
    }
}

fn described(start: &GuestStart) -> Option<Described> {
    match &start.guest.line {
        Some(line) => Described::own(&start.guest.name, line),
        None => named(&start.guest.id).cloned(),
    }
}

async fn environment(shell: PathBuf, folder: PathBuf) -> Environment {
    let looks = move || Environment::of_the_terminal(&shell, &folder, SHELL_ANSWERS_WITHIN).ok();
    let found = tokio::task::spawn_blocking(looks).await.ok().flatten();
    found.unwrap_or_else(|| {
        tracing::warn!("the shell does not tell its variables, an agent gets those of the host");
        Environment::of_this_process()
    })
}

impl Ground {
    async fn prepares(self, start: GuestStart) -> Result<Begins, Lacks> {
        let agent = described(&start).ok_or(Lacks::Program)?;
        let environment = environment(start.shell, start.folder.clone()).await;
        let mut command = agent.command(&environment, &start.folder, self.session)?;
        command.envs(start.env);
        agent.is_guarded_from_inside(&mut command, &self.home, &self.forwarder);
        let (seats, leaders) = (self.seats, self.leaders);
        Ok(Begins {
            agent: agent.id,
            command,
            folder: start.folder,
            titles_are_commands: agent.titles_are_commands,
            conversation: start.conversation,
            servers: start.tools.as_deref().map(servers_in).unwrap_or_default(),
            notes: Arc::new(move |leader| {
                leaders.has(leader);
                seats.also_has(leader);
            }),
        })
    }
}

fn failed(trouble: GuestTrouble, said: Option<&str>) -> SessionChange {
    let cause = Cause::Guest(trouble);
    let note = cause.told().into();
    let trouble = Trouble::new(cause).cutting_short(true);
    SessionChange::Settled {
        status: AgentStatus::Failed,
        note,
        trouble: Some(trouble.with_words(said.unwrap_or_default())),
    }
}

fn settled(over: &Over) -> SessionChange {
    match over {
        Over::Closed => SessionChange::Settled {
            status: AgentStatus::Done,
            note: Told::EndedInUsta.into(),
            trouble: None,
        },
        Over::Lacks(lacks) => {
            let (trouble, said) = lacks.trouble();
            failed(trouble, said)
        }
        Over::Fell(exit) => failed(GuestTrouble::Closed { code: exit.code }, Some(&exit.said)),
        Over::Deaf => failed(GuestTrouble::Deaf, None),
    }
}

async fn ends(talk: &Talk, leaders: &Leaders) -> Over {
    loop {
        tokio::select! {
            over = talk.is_over() => return over,
            () = sleep(LOOKS_ROUND_EVERY) => {
                if leaders.has_many() {
                    leaders.forgets_the_gone();
                }
            }
        }
    }
}

impl Guests {
    pub(crate) fn sit_down(
        bus: &EventBus,
        bridge: &Bridge,
        home: &Path,
        seats: Arc<Seats>,
        errands: mpsc::UnboundedSender<Errand>,
    ) -> Arc<Self> {
        let heard = bus.queue(is_about_guests);
        let guests = Arc::new(Self {
            speakers: bridge.speakers(),
            forwarder: bridge.forwarder().clone(),
            home: home.to_owned(),
            seats,
            errands,
            all: Mutex::default(),
            count: watch::Sender::default(),
        });
        tokio::spawn(hears(Arc::downgrade(&guests), heard));
        guests
    }

    fn does(self: &Arc<Self>, session: SessionId, wish: GuestWish) {
        if let GuestWish::Begin(start) = wish {
            return self.is_called(session, start);
        }
        match (wish, held(&self.all).get_mut(&session)) {
            (GuestWish::Say(text), Some(sits)) => sits.talk.says(text),
            (GuestWish::Choose { setting, value }, Some(sits)) => {
                sits.talk.chooses(setting, value);
            }
            (GuestWish::Stop, Some(sits)) => sits.talk.stops(),
            (GuestWish::Close, Some(sits)) => sits.leaves(),
            (GuestWish::Begin(_), Some(_)) => {}
            (_, None) => tracing::warn!(%session, "a window speaks to an agent that is not here"),
        }
    }

    fn is_called(self: &Arc<Self>, session: SessionId, start: Box<GuestStart>) {
        if let Some(sits) = held(&self.all).get_mut(&session) {
            if sits.is_leaving {
                sits.next = Some(start);
            }
            return;
        }
        self.begins(session, *start);
    }

    fn begins(self: &Arc<Self>, session: SessionId, start: GuestStart) {
        if start.conversation.is_some() {
            self.settles(
                session,
                SessionChange::Settled {
                    status: AgentStatus::Idle,
                    note: Told::Resuming.into(),
                    trouble: None,
                },
            );
        }
        let leaders = Leaders::default();
        let ground = Ground {
            session,
            home: self.home.clone(),
            forwarder: self.forwarder.clone(),
            seats: Arc::clone(&self.seats),
            leaders: leaders.clone(),
        };
        let speaker = self.speakers.of(session);
        let talk = Arc::new(Talk::begins(ground.prepares(start), speaker));
        let sits = Sits {
            talk: Arc::clone(&talk),
            is_leaving: false,
            next: None,
        };
        self.changes(|all| all.insert(session, sits));
        self.seats.changes.notify_waiters();
        let guests = Arc::downgrade(self);
        tokio::spawn(async move {
            let over = ends(&talk, &leaders).await;
            end(&leaders.left()).await;
            if let Some(guests) = guests.upgrade() {
                guests.is_gone(session, &over);
            }
        });
    }

    fn is_gone(self: &Arc<Self>, session: SessionId, over: &Over) {
        tracing::info!(%session, "a guest left");
        let gone = self.changes(|all| all.remove(&session));
        match gone.and_then(|sits| sits.next) {
            Some(next) => self.begins(session, *next),
            None => self.settles(session, settled(over)),
        }
        self.seats.changes.notify_waiters();
    }

    fn settles(&self, session: SessionId, change: SessionChange) {
        let _ = self.errands.send(Errand::Settles(session, change));
    }

    fn closes(&self, session: SessionId) {
        if let Some(sits) = held(&self.all).get_mut(&session) {
            sits.next = None;
            sits.leaves();
        }
    }

    fn changes<R>(&self, change: impl FnOnce(&mut HashMap<SessionId, Sits>) -> R) -> R {
        let mut all = held(&self.all);
        let changed = change(&mut all);
        self.count.send_replace(all.len());
        changed
    }

    pub(crate) fn count(&self) -> watch::Receiver<usize> {
        self.count.subscribe()
    }

    pub(crate) fn is_empty(&self) -> bool {
        held(&self.all).is_empty()
    }

    pub(crate) async fn all_leave(&self) -> usize {
        let mut all = Vec::new();
        for sits in held(&self.all).values_mut() {
            sits.next = None;
            sits.leaves();
            all.push(Arc::clone(&sits.talk));
        }
        let leave = async {
            for talk in &all {
                talk.is_over().await;
            }
        };
        if timeout(ALL_LEAVE_WITHIN, leave).await.is_err() {
            tracing::warn!("a guest does not leave, its processes are ended");
        }
        all.len()
    }
}
