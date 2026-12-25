use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinError;
use tokio::time::Instant;

use super::losses::Losses;
use super::weight::weight;
use crate::bus::BusEvent;
use crate::error::{StoreError, StoreTrouble};
use crate::ids::{EventId, SessionId};
use crate::trace::{TraceEvent, TraceKind};

const USUAL_BATCH: usize = 256;
const LARGE_BATCH: usize = 2_048;
pub(super) const MANY: usize = 4_096;
const MAX_BYTES: usize = 256 * 1024 * 1024;
const MAX_REFUSALS: u32 = 5;
const FIRST_PAUSE: Duration = Duration::from_millis(100);
const LONGEST_PAUSE: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Row {
    Trace(EventId),
    Session(SessionId),
}

impl Row {
    fn of(event: &BusEvent) -> Option<Self> {
        match event {
            BusEvent::Trace(event) if event.kind != TraceKind::Drawing => {
                Some(Self::Trace(event.id))
            }
            BusEvent::Session(session) => Some(Self::Session(session.id)),
            _ => None,
        }
    }
}

struct Held {
    event: BusEvent,
    row: Option<Row>,
    bytes: usize,
    is_aside: bool,
}

impl Held {
    fn is_a_line(&self) -> bool {
        matches!(self.row, Some(Row::Trace(_)))
    }
}

fn is_a_border(event: &BusEvent) -> bool {
    matches!(
        event,
        BusEvent::SessionDeleted(_) | BusEvent::ProjectRemoved(_)
    )
}

pub(super) type Outcome = Result<Result<(), StoreError>, JoinError>;

#[derive(Default)]
pub(super) struct Backlog {
    aside: VecDeque<Held>,
    waiting: VecDeque<Held>,
    writing: Vec<Held>,
    front: u64,
    latest: HashMap<Row, u64>,
    bytes: usize,
    lines: usize,
    one_by_one: usize,
    refusals: u32,
    outage: Option<Outage>,
    losses: Losses,
    tells: Option<watch::Sender<Option<StoreTrouble>>>,
    count: Arc<AtomicUsize>,
}

#[derive(Clone, Copy)]
struct Outage {
    retry_at: Instant,
    pause: Duration,
}

impl Backlog {
    pub(super) fn telling(tells: watch::Sender<Option<StoreTrouble>>) -> Self {
        Self {
            tells: Some(tells),
            ..Self::default()
        }
    }

    pub(super) fn count(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.count)
    }

    fn tell(&self, trouble: Option<StoreTrouble>) {
        if let Some(tells) = &self.tells {
            tells.send_if_modified(|told| {
                let is_news = *told != trouble;
                *told = trouble;
                is_news
            });
        }
    }

    pub(super) fn push(&mut self, event: BusEvent) {
        self.losses.comes_again(&event);
        if is_a_border(&event) {
            self.latest.clear();
        }
        let held = Held {
            row: Row::of(&event),
            bytes: weight(&event) + size_of::<Held>(),
            is_aside: false,
            event,
        };
        self.bytes += held.bytes;
        match held.row.and_then(|row| self.place_of(row)) {
            Some(at) => {
                self.bytes -= self.waiting[at].bytes;
                self.waiting[at] = held;
            }
            None => {
                if let Some(row) = held.row {
                    self.latest.insert(row, self.end());
                }
                self.lines += usize::from(held.is_a_line());
                self.waiting.push_back(held);
            }
        }
        while self.bytes > MAX_BYTES && self.waiting.len() > 1 {
            self.lose_the_oldest();
        }
        self.counts();
    }

    fn counts(&self) {
        self.count.store(self.lines, Ordering::Relaxed);
    }

    fn place_of(&self, row: Row) -> Option<usize> {
        let number = *self.latest.get(&row)?;
        usize::try_from(number.checked_sub(self.front)?).ok()
    }

    fn pop(&mut self) -> Option<Held> {
        let held = self.waiting.pop_front()?;
        if let Some(row) = held.row
            && self.latest.get(&row) == Some(&self.front)
        {
            self.latest.remove(&row);
        }
        self.front += 1;
        Some(held)
    }

    fn lose_the_oldest(&mut self) {
        let Some(oldest) = self.pop() else {
            return;
        };
        if matches!(oldest.event, BusEvent::Trace(_)) {
            self.bytes -= oldest.bytes;
            self.lose(&oldest);
        } else {
            self.put_aside(oldest);
        }
    }

    fn put_aside(&mut self, held: Held) {
        let border = self.aside.iter().rposition(|held| is_a_border(&held.event));
        let begin = border.map_or(0, |at| at + 1);
        let same = (begin..self.aside.len())
            .find(|at| held.row.is_some() && self.aside[*at].row == held.row);
        let held = Held {
            is_aside: true,
            ..held
        };
        match same {
            Some(at) => {
                self.bytes -= self.aside[at].bytes;
                self.aside[at] = held;
            }
            None => self.aside.push_back(held),
        }
    }

    fn lose(&mut self, lost: &Held) {
        if self.losses.is_empty() {
            tracing::error!("events are lost before they could be stored");
        }
        self.losses.add(&lost.event);
        self.lines -= usize::from(lost.is_a_line());
    }

    pub(super) fn end(&self) -> u64 {
        self.front + self.waiting.len() as u64
    }

    pub(super) fn is_stored_up_to(&self, mark: u64) -> bool {
        self.writing.is_empty() && self.aside.is_empty() && self.front >= mark
    }

    pub(super) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(super) fn len(&self) -> usize {
        self.aside.len() + self.waiting.len() + self.writing.len()
    }

    pub(super) fn due_at(&self) -> Option<Instant> {
        match self.outage {
            Some(outage) => Some(outage.retry_at),
            None => (!self.is_empty()).then(Instant::now),
        }
    }

    pub(super) fn next_batch(&mut self) -> Vec<BusEvent> {
        let most = match self.waiting.len() {
            _ if self.one_by_one > 0 => 1,
            many if many > MANY => LARGE_BATCH,
            _ => USUAL_BATCH,
        };
        for _ in 0..most {
            let next = self.aside.pop_front().or_else(|| self.pop());
            let Some(held) = next else { break };
            self.writing.push(held);
        }
        self.writing.iter().map(|held| held.event.clone()).collect()
    }

    pub(super) fn learn(&mut self, outcome: Outcome) -> bool {
        let count = self.writing.len();
        match outcome {
            Ok(Ok(())) => {
                self.stored(count);
                true
            }
            Ok(Err(error)) if error.is_about_the_data() && count > 1 => {
                self.one_by_one = count;
                self.take_back();
                true
            }
            Ok(Err(error)) => self.refused(&error),
            Err(error) => {
                tracing::error!(%error, "recorder write task failed");
                self.take_back();
                self.pause();
                false
            }
        }
    }

    fn take_back(&mut self) {
        while let Some(held) = self.writing.pop() {
            if held.is_aside || !self.aside.is_empty() {
                self.aside.push_front(Held {
                    is_aside: true,
                    ..held
                });
                continue;
            }
            self.front -= 1;
            if let Some(row) = held.row {
                self.latest.entry(row).or_insert(self.front);
            }
            self.waiting.push_front(held);
        }
    }

    fn stored(&mut self, count: usize) {
        for held in self.writing.drain(..) {
            self.bytes -= held.bytes;
            self.lines -= usize::from(held.is_a_line());
        }
        self.one_by_one = self.one_by_one.saturating_sub(count);
        self.refusals = 0;
        self.is_well_again();
        self.counts();
    }

    fn is_well_again(&mut self) {
        if self.outage.take().is_some() {
            self.tell(None);
            tracing::info!("events are being stored again");
        }
    }

    fn refused(&mut self, error: &StoreError) -> bool {
        if error.is_about_the_data() {
            self.refusals += 1;
            if self.refusals >= MAX_REFUSALS {
                tracing::error!(%error, "dropping an event the store keeps refusing");
                self.give_up_on_it();
                return true;
            }
        }
        if self.outage.is_none() {
            tracing::error!(%error, "events are not being stored, retrying");
        }
        if !error.is_about_the_data() {
            self.tell(Some(error.trouble()));
        }
        self.take_back();
        self.pause();
        false
    }

    fn give_up_on_it(&mut self) {
        for lost in std::mem::take(&mut self.writing) {
            self.bytes -= lost.bytes;
            self.lose(&lost);
        }
        self.one_by_one = self.one_by_one.saturating_sub(1);
        self.refusals = 0;
        if self.is_empty() {
            self.is_well_again();
        }
        self.counts();
    }

    fn pause(&mut self) {
        let pause = self
            .outage
            .map_or(FIRST_PAUSE, |outage| (outage.pause * 2).min(LONGEST_PAUSE));
        self.outage = Some(Outage {
            retry_at: Instant::now() + pause,
            pause,
        });
    }

    pub(super) fn news_of_losses(&mut self) -> Vec<TraceEvent> {
        match self.outage {
            Some(_) => Vec::new(),
            None => self.losses.news(),
        }
    }
}

#[cfg(test)]
mod tests;
