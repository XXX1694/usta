mod door;

use std::collections::HashSet;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, EventBus, SessionId};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Instant, interval, sleep_until};

pub(crate) use door::MacDoor;

const LETS_GO_AFTER: Duration = Duration::from_secs(60);
const LOOKS_AT_POWER_EVERY: Duration = Duration::from_secs(60);
const KEEPS_ANEW_EVERY: Duration = Duration::from_secs(5 * 60);
const LOOKS_AT_AGENTS_EVERY: Duration = Duration::from_secs(2);
const LOW: u8 = 20;
const ENOUGH: u8 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Power {
    pub(crate) is_plugged: bool,
    pub(crate) percent: Option<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Need {
    #[default]
    Nothing,
    OnlyWhenPlugged,
    Works,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stands {
    pub(crate) power: Power,
    pub(crate) is_low: bool,
    pub(crate) is_kept: bool,
    pub(crate) is_refused: bool,
}

pub(crate) trait Door: Send + 'static {
    fn power(&self) -> Power;
    fn keeps(&mut self) -> bool;
    fn lets_go(&mut self);
}

pub fn is_on_battery() -> bool {
    !MacDoor::default().power().is_plugged
}

struct Keeper<D> {
    door: D,
    stands: Stands,
    was_needed: bool,
    needed_until: Option<Instant>,
    looked_at: Instant,
    kept_at: Option<Instant>,
}

impl<D: Door> Keeper<D> {
    fn at(door: D) -> Self {
        let power = door.power();
        Self {
            door,
            stands: Stands {
                power,
                is_low: is_low(power, false),
                is_kept: false,
                is_refused: false,
            },
            was_needed: false,
            needed_until: None,
            looked_at: Instant::now(),
            kept_at: None,
        }
    }

    fn looks(&mut self, need: Need) -> Stands {
        let now = Instant::now();
        if now >= self.looked_at + LOOKS_AT_POWER_EVERY {
            self.looked_at = now;
            self.stands.power = self.door.power();
            self.stands.is_low = is_low(self.stands.power, self.stands.is_low);
        }
        let is_needed = match need {
            Need::Nothing => false,
            Need::OnlyWhenPlugged => self.stands.power.is_plugged,
            Need::Works => true,
        };
        if std::mem::replace(&mut self.was_needed, is_needed) && !is_needed {
            self.needed_until = Some(now + LETS_GO_AFTER);
        }
        let is_wanted = is_needed || self.needed_until.is_some_and(|until| now < until);
        match is_wanted && !self.stands.is_low {
            true => self.keeps(now),
            false => self.lets_go(is_wanted),
        }
        self.stands
    }

    fn keeps(&mut self, now: Instant) {
        if self.kept_at.is_some_and(|at| now < at + KEEPS_ANEW_EVERY) {
            return;
        }
        self.kept_at = Some(now);
        self.stands.is_kept = self.door.keeps();
        self.stands.is_refused = !self.stands.is_kept;
    }

    fn lets_go(&mut self, is_wanted: bool) {
        if self.kept_at.take().is_some() {
            self.door.lets_go();
        }
        if !is_wanted {
            self.needed_until = None;
        }
        self.stands.is_kept = false;
        self.stands.is_refused = false;
    }

    fn looks_again_at(&self) -> Instant {
        let anew = self.kept_at.map(|at| at + KEEPS_ANEW_EVERY);
        let power = Some(self.looked_at + LOOKS_AT_POWER_EVERY);
        let now = Instant::now();
        let ends = self.needed_until.filter(|until| *until > now);
        let soonest = [anew, power, ends].into_iter().flatten().min();
        soonest.unwrap_or(now + LOOKS_AT_POWER_EVERY)
    }
}

fn is_low(power: Power, was_low: bool) -> bool {
    let bound = if was_low { ENOUGH } else { LOW };
    !power.is_plugged && power.percent.is_some_and(|percent| percent < bound)
}

pub(crate) struct Awake {
    pub(crate) stands: watch::Receiver<Stands>,
    keeps: JoinHandle<()>,
}

impl Drop for Awake {
    fn drop(&mut self) {
        self.keeps.abort();
    }
}

pub(crate) fn keeps_awake(mut need: watch::Receiver<Need>, door: impl Door) -> Awake {
    let mut keeper = Keeper::at(door);
    let (tell, stands) = watch::channel(keeper.stands);
    let keeps = tokio::spawn(async move {
        loop {
            let wanted = *need.borrow_and_update();
            let now = keeper.looks(wanted);
            tell.send_if_modified(|before| {
                let is_news = *before != now;
                if is_news && before.is_refused != now.is_refused && now.is_refused {
                    tracing::warn!("macOS did not let the host keep this Mac awake");
                }
                *before = now;
                is_news
            });
            tokio::select! {
                changed = need.changed() => {
                    if changed.is_err() {
                        break;
                    }
                }
                () = sleep_until(keeper.looks_again_at()) => {}
            }
        }
    });
    Awake { stands, keeps }
}

fn tells(tell: &watch::Sender<Need>, at_work: &HashSet<SessionId>) {
    let now = match at_work.is_empty() {
        true => Need::Nothing,
        false => Need::Works,
    };
    tell.send_if_modified(|before| std::mem::replace(before, now) != now);
}

pub(crate) fn who_works(
    bus: &EventBus,
    has_lost_its_agent: impl Fn(SessionId) -> bool + Send + 'static,
) -> watch::Receiver<Need> {
    let (tell, need) = watch::channel(Need::Nothing);
    let mut heard =
        bus.queue(|event| matches!(event, BusEvent::Session(_) | BusEvent::SessionDeleted(_)));
    tokio::spawn(async move {
        let mut at_work: HashSet<SessionId> = HashSet::new();
        let mut looks = interval(LOOKS_AT_AGENTS_EVERY);
        loop {
            let event = tokio::select! {
                event = heard.recv() => event,
                _ = looks.tick() => {
                    at_work.retain(|session| !has_lost_its_agent(*session));
                    tells(&tell, &at_work);
                    continue;
                }
            };
            let Some(event) = event else { break };
            match event {
                BusEvent::Session(session) if session.agent_status == AgentStatus::Working => {
                    at_work.insert(session.id);
                }
                BusEvent::Session(session) => {
                    at_work.remove(&session.id);
                }
                BusEvent::SessionDeleted(session) => {
                    at_work.remove(&session);
                }
                _ => {}
            }
            tells(&tell, &at_work);
            if tell.is_closed() {
                break;
            }
        }
    });
    need
}

pub(crate) fn who_needs_more(
    mut one: watch::Receiver<Need>,
    mut other: watch::Receiver<Need>,
) -> watch::Receiver<Need> {
    let (tell, need) = watch::channel(Need::Nothing);
    tokio::spawn(async move {
        loop {
            let (first, second) = (*one.borrow_and_update(), *other.borrow_and_update());
            let now = first.max(second);
            tell.send_if_modified(|before| std::mem::replace(before, now) != now);
            let is_over = tokio::select! {
                changed = one.changed() => changed.is_err(),
                changed = other.changed() => changed.is_err(),
                () = tell.closed() => true,
            };
            if is_over {
                break;
            }
        }
    });
    need
}

#[cfg(test)]
mod tests;
