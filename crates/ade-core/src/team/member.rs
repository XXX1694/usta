use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};

use super::entry::{Entry, Launch, What};
use super::span::{QUIET, Span, SpanKind, Spans, Stretch, idle_while, joined};
use crate::ids::EventId;
use crate::timeline::{RowKind, RowLabel};
use crate::toll::Toll;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Starts,
    Works,
    AsksYou,
    Waits,
    Done,
    Failed,
    Left,
}

impl Standing {
    pub fn is_open(self) -> bool {
        !matches!(self, Standing::Done | Standing::Failed | Standing::Left)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ending {
    standing: Standing,
    at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Act {
    id: EventId,
    holds: bool,
    stretch: Stretch,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    key: Option<EventId>,
    by: Option<EventId>,
    kind: String,
    name: Option<String>,
    task: String,
    agent: Option<String>,
    began: DateTime<Utc>,
    round_from: DateTime<Utc>,
    worked: TimeDelta,
    heard: DateTime<Utc>,
    rounds: usize,
    steps: usize,
    denied: usize,
    running: Vec<Arc<Entry>>,
    latest: Option<Arc<Entry>>,
    asks: Vec<Arc<Entry>>,
    report: Option<Arc<Entry>>,
    fault: Option<String>,
    said: Option<String>,
    toll: Option<Toll>,
    ending: Option<Ending>,
    spans: Spans,
    acts: Vec<Act>,
    failures: Vec<DateTime<Utc>>,
    drives: bool,
    pub(super) waits_for: Vec<EventId>,
}

impl Member {
    pub(super) fn met(key: Option<EventId>, kind: &str, at: DateTime<Utc>) -> Self {
        let mut spans = Spans::default();
        spans.turn(SpanKind::Work, at);
        Self {
            key,
            by: None,
            kind: kind.to_owned(),
            name: None,
            task: String::new(),
            agent: None,
            began: at,
            round_from: at,
            worked: TimeDelta::zero(),
            heard: at,
            rounds: 1,
            steps: 0,
            denied: 0,
            running: Vec::new(),
            latest: None,
            asks: Vec::new(),
            report: None,
            fault: None,
            said: None,
            toll: None,
            ending: None,
            spans,
            acts: Vec::new(),
            failures: Vec::new(),
            drives: false,
            waits_for: Vec::new(),
        }
    }

    pub(super) fn launched(&mut self, launch: &Launch, by: Option<EventId>) {
        self.kind.clone_from(&launch.kind);
        self.name.clone_from(&launch.name);
        self.task.clone_from(&launch.task);
        self.by = by;
        self.known_as(launch.agent.as_deref());
    }

    pub(super) fn known_as(&mut self, agent: Option<&str>) {
        if self.agent.is_none() {
            self.agent = agent.map(str::to_owned);
        }
    }

    pub fn key(&self) -> Option<EventId> {
        self.key
    }

    pub fn is_main(&self) -> bool {
        self.key.is_none()
    }

    pub fn launched_by(&self) -> Option<EventId> {
        self.by
    }

    pub fn kind(&self) -> &str {
        &self.kind
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn task(&self) -> &str {
        &self.task
    }

    pub fn agent_id(&self) -> Option<&str> {
        self.agent.as_deref()
    }

    pub fn began(&self) -> DateTime<Utc> {
        self.began
    }

    pub fn heard(&self) -> DateTime<Utc> {
        self.heard
    }

    pub fn ended(&self) -> Option<DateTime<Utc>> {
        self.ending.map(|ending| ending.at)
    }

    pub fn spans(&self) -> &[Span] {
        self.spans.all()
    }

    pub fn failures(&self) -> &[DateTime<Utc>] {
        &self.failures
    }

    pub fn drives_a_device(&self) -> bool {
        self.drives
    }

    pub fn round_began(&self) -> DateTime<Utc> {
        self.round_from
    }

    pub fn failed_before_this_round(&self) -> bool {
        let last = self.spans().iter().rev().filter_map(|span| span.until);
        let last = last.filter(|until| *until <= self.round_from).max();
        self.failures
            .last()
            .is_some_and(|failed| Some(*failed) == last)
    }

    pub fn rounds(&self) -> usize {
        self.rounds
    }

    pub fn steps(&self) -> usize {
        self.steps
    }

    pub fn denied(&self) -> usize {
        self.denied
    }

    pub fn toll(&self) -> Option<Toll> {
        self.toll
    }

    pub fn asks(&self) -> &[Arc<Entry>] {
        &self.asks
    }

    pub fn waits_for(&self) -> &[EventId] {
        &self.waits_for
    }

    pub fn said(&self) -> Option<&str> {
        self.said.as_deref()
    }

    pub fn is_open(&self) -> bool {
        self.ending.is_none()
    }

    pub fn report(&self) -> Option<(EventId, &str)> {
        let entry = self.report.as_ref()?;
        let text = match &entry.what {
            What::Report(report) => report.text.as_str(),
            What::Launch(launch) => launch.said_back()?,
            _ => return None,
        };
        (!text.is_empty()).then_some((entry.id, text))
    }

    pub fn fault(&self) -> Option<&str> {
        self.fault.as_deref()
    }

    pub fn standing(&self) -> Standing {
        match self.ending {
            Some(ending) => ending.standing,
            None if !self.asks.is_empty() => Standing::AsksYou,
            None if !self.waits_for.is_empty() => Standing::Waits,
            None if self.steps == 0 && self.running.is_empty() && !self.is_main() => {
                Standing::Starts
            }
            None => Standing::Works,
        }
    }

    pub fn worked(&self, at: DateTime<Utc>) -> TimeDelta {
        match self.ending {
            Some(_) => self.worked,
            None => self.worked + (at - self.round_from).max(TimeDelta::zero()),
        }
    }

    pub fn doing(&self) -> Option<(&RowLabel, bool)> {
        let running = self.running.iter().rev();
        let now = running.filter_map(|entry| step_label(entry, true)).next();
        now.map(|label| (label, true)).or_else(|| {
            let latest = self.latest.as_ref()?;
            step_label(latest, false).map(|label| (label, false))
        })
    }

    pub fn latest(&self) -> Option<&Arc<Entry>> {
        self.running.last().or(self.latest.as_ref())
    }

    pub(super) fn has_a_step(&self) -> bool {
        self.running
            .iter()
            .any(|entry| !matches!(entry.what, What::Launch(_)))
    }

    pub(super) fn holds(&self, launch: EventId) -> bool {
        self.running.iter().any(|entry| entry.id == launch)
    }

    pub(super) fn at_work(&self) -> impl Iterator<Item = Stretch> + '_ {
        self.spans.whole()
    }

    pub(super) fn waited_while(&mut self, others: Vec<Stretch>, now: DateTime<Utc>) {
        let others = joined(others, now);
        let acts = |holds: bool| {
            let acts = self.acts.iter().filter(move |act| act.holds == holds);
            joined(acts.map(|act| act.stretch).collect(), now)
        };
        let mut waits = idle_while(&others, &acts(false), self.began, now);
        waits.extend(acts(true));
        self.spans.rests_in(&joined(waits, now), now);
    }

    pub(super) fn is_quiet(&self, at: DateTime<Utc>) -> bool {
        at - self.heard >= QUIET
    }

    pub(super) fn hear(&mut self, at: DateTime<Utc>) {
        self.heard = self.heard.max(at);
        if self.ending.is_some_and(|ending| at > ending.at) {
            self.wake(at);
        }
    }

    pub(super) fn wake(&mut self, at: DateTime<Utc>) {
        if self.ending.take().is_some() {
            self.round_from = at;
            self.rounds += 1;
            self.fault = None;
            self.spans.turn(SpanKind::Work, at);
        }
    }

    pub(super) fn begins(&mut self, entry: &Arc<Entry>, at: DateTime<Utc>) {
        self.hear(at);
        self.running.push(Arc::clone(entry));
        self.drives |= matches!(&entry.what, What::Step(step) if step.kind == RowKind::Device);
        self.acts.push(Act {
            id: entry.id,
            holds: matches!(entry.what, What::Launch(_)),
            stretch: Stretch {
                from: at,
                until: None,
            },
        });
    }

    pub(super) fn finishes(&mut self, entry: &Arc<Entry>, at: DateTime<Utc>) {
        self.running.retain(|running| running.id != entry.id);
        let mut acts = self.acts.iter_mut().rev();
        if let Some(act) = acts.find(|act| act.id == entry.id) {
            act.stretch.until = Some(at);
        }
        self.heard = self.heard.max(at);
        self.latest = Some(Arc::clone(entry));
    }

    pub(super) fn counts_a_step(&mut self) {
        self.steps += 1;
    }

    pub(super) fn asks_you(&mut self, entry: &Arc<Entry>, at: DateTime<Utc>) {
        self.hear(at);
        self.asks.push(Arc::clone(entry));
        self.spans.turn(SpanKind::Asks, at);
    }

    pub(super) fn was_answered(&mut self, ask: EventId, refused: bool, at: DateTime<Utc>) {
        self.asks.retain(|open| open.id != ask);
        self.denied += usize::from(refused);
        self.heard = self.heard.max(at);
        if self.asks.is_empty() && self.is_open() {
            self.spans.turn(SpanKind::Work, at);
        }
    }

    pub(super) fn says(&mut self, id: EventId, line: &str, at: DateTime<Utc>) {
        self.hear(at);
        self.acts.push(Act {
            id,
            holds: false,
            stretch: Stretch {
                from: at,
                until: Some(at),
            },
        });
        self.said = Some(line.to_owned());
    }

    pub(super) fn reports(&mut self, entry: &Arc<Entry>, toll: Option<Toll>) {
        self.report = Some(Arc::clone(entry));
        self.toll = toll.or(self.toll);
    }

    pub(super) fn ends(&mut self, standing: Standing, at: DateTime<Utc>) {
        if self.ending.is_none() {
            self.worked += (at - self.round_from).max(TimeDelta::zero());
        }
        self.heard = self.heard.max(at);
        self.running.clear();
        self.asks.clear();
        self.spans.close(at);
        self.ending = Some(Ending { standing, at });
    }

    pub(super) fn fails(&mut self, why: &str, at: DateTime<Utc>) {
        self.ends(Standing::Failed, at);
        self.failures.push(at);
        if !why.is_empty() {
            self.fault = Some(why.to_owned());
        }
    }
}

fn step_label(entry: &Entry, running: bool) -> Option<&RowLabel> {
    match &entry.what {
        What::Step(step) if running => Some(&step.now),
        What::Step(step) => Some(&step.done),
        _ => None,
    }
}
