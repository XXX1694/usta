use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::{
    Arrives, BusEvent, BusRecv, Crossing, EventBus, PermissionDecision, QuestionAnswer, TraceEvent,
    TraceKind, TracePayload, UserReply, Way, WindowId, wire,
};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::cards::{Cards, number_of};
use crate::clerk::{Clerk, Errand};
use crate::frame::LONGEST;
use crate::letters::LONGEST_EVENT;
use crate::outbox::Outbox;
use crate::wire::{LedgerIs, ToWindow};

const MOST_REMEMBERED: usize = 64;
const MOST_REFUSED: usize = 64;
const NOT_READ: &str = "the host cannot read this";
const NOT_ITS_WORD: &str = "a window does not say this";
const NOT_SHOWN: &str = "this card was not shown here";
const NOT_TAKEN: &str = "this word was refused before";
const NO_HELLO: &str = "say hello first";

type Shown = Arc<Mutex<BTreeSet<String>>>;

#[derive(Default)]
struct Known {
    heard: u64,
    refused: VecDeque<u64>,
    bridge: Option<Bridge>,
    seen: u64,
}

struct Bridge {
    arrives: Arrives,
    outbox: Arc<Outbox>,
    shown: Shown,
    carries: JoinHandle<()>,
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.carries.abort();
        self.outbox.closes();
    }
}

#[derive(Default)]
struct All {
    known: HashMap<WindowId, Known>,
    clock: u64,
}

pub(crate) struct Windows {
    bus: EventBus,
    cards: Cards,
    all: Mutex<All>,
}

fn held<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn told(event: &BusEvent) -> ToWindow {
    let longest = match event {
        BusEvent::Trace(row) if row.is_a_card() => LONGEST,
        _ => LONGEST_EVENT,
    };
    match wire::write(event) {
        Ok(written) if written.len() <= longest => ToWindow::Event(written),
        Ok(_) => ToWindow::Lagged(1),
        Err(error) => {
            tracing::error!(%error, "an event cannot be told to a window");
            ToWindow::Lagged(1)
        }
    }
}

fn notes(shown: &Shown, event: &BusEvent) {
    let BusEvent::Trace(row) = event else {
        return;
    };
    match number_of(row) {
        Some((number, true)) => held(shown).insert(number.to_owned()),
        Some((number, false)) => held(shown).remove(number),
        None => false,
    };
}

async fn carries(
    mut crossing: Crossing,
    mut ledger: watch::Receiver<LedgerIs>,
    outbox: Arc<Outbox>,
    shown: Shown,
) {
    let mut may_change = true;
    loop {
        let said = tokio::select! {
            biased;
            changed = ledger.changed(), if may_change => {
                may_change = changed.is_ok();
                ToWindow::Ledger(ledger.borrow_and_update().clone())
            }
            left = crossing.leaves() => match left {
                BusRecv::Event(event) => {
                    notes(&shown, &event);
                    told(&event)
                }
                BusRecv::Lagged(count) => ToWindow::Lagged(count),
                BusRecv::Closed => return,
            },
        };
        outbox.has_room().await;
        outbox.say(said);
    }
}

fn is_of_a_lent_tool(row: &TraceEvent) -> bool {
    match &row.payload {
        TracePayload::Device { .. }
        | TracePayload::Drawing { .. }
        | TracePayload::Redrawn { .. } => true,
        TracePayload::None => row.kind == TraceKind::Message,
        _ => false,
    }
}

fn may_come(event: &BusEvent, shown: &Shown) -> Result<(), &'static str> {
    match event {
        BusEvent::Reply(reply) => match &**reply {
            UserReply::Permission { request_id, .. }
            | UserReply::Question { request_id, .. }
            | UserReply::Several { request_id, .. } => {
                let was_shown = held(shown).contains(request_id);
                was_shown.then_some(()).ok_or(NOT_SHOWN)
            }
            UserReply::Phone { news, .. } => news.is_a_wish().then_some(()).ok_or(NOT_ITS_WORD),
            UserReply::PermissionMode { .. }
            | UserReply::HasTextOf { .. }
            | UserReply::TrustsTheText { .. }
            | UserReply::AsksInTerminal { .. }
            | UserReply::AnsweredInTerminal { .. } => Ok(()),
        },
        BusEvent::Trace(row) if is_of_a_lent_tool(row) => Ok(()),
        BusEvent::Session(_)
        | BusEvent::SessionDeleted(_)
        | BusEvent::Project(_)
        | BusEvent::ProjectRemoved(_)
        | BusEvent::GoBack(_)
        | BusEvent::Forge(..)
        | BusEvent::Mends(..)
        | BusEvent::Guest(_)
        | BusEvent::Change(..) => Ok(()),
        _ => Err(NOT_ITS_WORD),
    }
}

fn is_one_press(reply: &UserReply) -> bool {
    match reply {
        UserReply::Permission {
            decision, reason, ..
        } => {
            let is_plain = matches!(
                decision,
                PermissionDecision::AllowOnce | PermissionDecision::Deny
            );
            is_plain && reason.is_none()
        }
        UserReply::Question { answer, .. } => matches!(answer, QuestionAnswer::Chosen { .. }),
        _ => false,
    }
}

fn may_be_answered(event: &BusEvent, shown: &Shown) -> Result<(), &'static str> {
    match event {
        BusEvent::Reply(reply) if is_one_press(reply) => may_come(event, shown),
        _ => Err(NOT_ITS_WORD),
    }
}

type May = fn(&BusEvent, &Shown) -> Result<(), &'static str>;

impl Windows {
    pub(crate) fn on(bus: EventBus) -> Self {
        Self {
            cards: Cards::on(&bus),
            bus,
            all: Mutex::default(),
        }
    }

    pub(crate) fn welcomes(
        &self,
        window: WindowId,
        outbox: &Arc<Outbox>,
        mut ledger: watch::Receiver<LedgerIs>,
        welcome: impl FnOnce(u64, Vec<u64>, LedgerIs) -> ToWindow,
    ) {
        let mut all = held(&self.all);
        all.clock += 1;
        let now = all.clock;
        let known = all.known.entry(window).or_default();
        known.seen = now;
        known.bridge = None;
        let crossing = self.bus.crossing(Way::ToAWindow);
        let arrives = crossing.arrives();
        let now = ledger.borrow_and_update().clone();
        let refused = known.refused.iter().copied().collect();
        outbox.say(welcome(known.heard, refused, now));
        let shown = Shown::default();
        self.cards.are_told(|card| {
            let card = BusEvent::Trace(card);
            notes(&shown, &card);
            outbox.say(told(&card));
        });
        let carries = carries(crossing, ledger, Arc::clone(outbox), Arc::clone(&shown));
        known.bridge = Some(Bridge {
            arrives,
            outbox: Arc::clone(outbox),
            shown,
            carries: tokio::spawn(carries),
        });
        all.forgets_the_oldest();
    }

    pub(crate) fn tells_what_waits(&self, outbox: &Outbox) {
        let tells = |card| outbox.say(told(&BusEvent::Trace(card)));
        self.cards.are_told(tells);
    }

    pub(crate) fn says(
        &self,
        window: Option<WindowId>,
        number: u64,
        written: &[u8],
        clerk: &Clerk,
    ) -> Result<u64, &'static str> {
        self.takes(window, (number, written), clerk, may_come)
    }

    pub(crate) fn answers(
        &self,
        lamp: WindowId,
        number: u64,
        written: &[u8],
        clerk: &Clerk,
    ) -> Result<u64, &'static str> {
        self.takes(Some(lamp), (number, written), clerk, may_be_answered)
    }

    fn takes(
        &self,
        window: Option<WindowId>,
        (number, written): (u64, &[u8]),
        clerk: &Clerk,
        may: May,
    ) -> Result<u64, &'static str> {
        let mut all = held(&self.all);
        let known = window.and_then(|window| all.known.get_mut(&window));
        let known = known.ok_or(NO_HELLO)?;
        if known.refused.contains(&number) {
            return Err(NOT_TAKEN);
        }
        if number <= known.heard {
            return Ok(number);
        }
        let bridge = known.bridge.as_ref().ok_or(NO_HELLO)?;
        let read = wire::read(written).map_err(|error| {
            tracing::warn!(%error, "a window said what the host cannot read");
            NOT_READ
        });
        let taken = read.and_then(|event| may(&event, &bridge.shown).map(|()| event));
        let arrives = bridge.arrives.clone();
        known.heard = number;
        match taken {
            Ok(event) => {
                clerk.takes(Errand::Tells(arrives, event));
                Ok(number)
            }
            Err(why) => {
                known.refused.push_back(number);
                let too_many = known.refused.len().saturating_sub(MOST_REFUSED);
                known.refused.drain(..too_many);
                Err(why)
            }
        }
    }

    pub(crate) fn forgets(&self, lamp: WindowId) {
        held(&self.all).known.remove(&lamp);
    }

    #[cfg(test)]
    pub(crate) fn bridges(&self) -> usize {
        let all = held(&self.all);
        let stand = all.known.values().filter(|known| known.bridge.is_some());
        stand.count()
    }

    #[cfg(test)]
    pub(crate) fn remembered(&self) -> usize {
        held(&self.all).known.len()
    }

    pub(crate) fn goes(&self, window: WindowId, outbox: &Arc<Outbox>) {
        if let Some(known) = held(&self.all).known.get_mut(&window) {
            let is_this = |bridge: &mut Bridge| Arc::ptr_eq(&bridge.outbox, outbox);
            known.bridge.take_if(is_this);
        }
    }
}

impl All {
    fn forgets_the_oldest(&mut self) {
        while self.known.len() > MOST_REMEMBERED {
            let gone = self
                .known
                .iter()
                .filter(|(_, known)| known.bridge.is_none());
            let Some(oldest) = gone.min_by_key(|(_, known)| known.seen).map(|(id, _)| *id) else {
                return;
            };
            self.known.remove(&oldest);
        }
    }
}

#[cfg(test)]
mod tests;
