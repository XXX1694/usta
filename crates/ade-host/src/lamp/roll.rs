use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, QueueStep, QueueTaskId, SessionId, TaskSession, TraceEvent};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::cards::number_of;

pub const MOST_TOLD: usize = 6;
const LONGEST_CARD: usize = 32 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waits {
    pub session: Arc<TaskSession>,
    #[serde(default)]
    pub card: Option<Arc<TraceEvent>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Roll {
    #[serde(default)]
    pub works: usize,
    #[serde(default)]
    pub waits: Vec<Waits>,
    #[serde(default)]
    pub more: usize,
}

impl Roll {
    pub fn says_something(&self) -> bool {
        self.works > 0 || self.waiting() > 0
    }

    pub fn waiting(&self) -> usize {
        self.waits.len() + self.more
    }

    pub fn cards(&self) -> impl Iterator<Item = &str> {
        let cards = self.waits.iter().filter_map(|waits| waits.card.as_deref());
        cards.filter_map(|card| number_of(card).map(|(number, _)| number))
    }
}

#[derive(Default)]
pub(crate) struct Known {
    sessions: HashMap<SessionId, Arc<TaskSession>>,
    cards: BTreeMap<String, Arc<TraceEvent>>,
    tasks: HashMap<QueueTaskId, Option<SessionId>>,
}

fn is_at_work(step: QueueStep) -> bool {
    matches!(
        step,
        QueueStep::Preparing | QueueStep::Starting | QueueStep::Working | QueueStep::Checking
    )
}

fn is_told_whole(card: &TraceEvent) -> bool {
    serde_json::to_vec(card).is_ok_and(|written| written.len() <= LONGEST_CARD)
}

impl Known {
    pub(crate) fn is_about(event: &BusEvent) -> bool {
        match event {
            BusEvent::Session(_)
            | BusEvent::SessionDeleted(_)
            | BusEvent::QueueTask(_)
            | BusEvent::QueueTaskRemoved(_) => true,
            BusEvent::Trace(row) => row.is_a_card(),
            _ => false,
        }
    }

    pub(crate) fn has_nobody(&self) -> bool {
        self.sessions.is_empty() && self.cards.is_empty() && self.tasks.is_empty()
    }

    pub(crate) fn learns(&mut self, event: &BusEvent) {
        match event {
            BusEvent::Session(session) => {
                let is_here = matches!(
                    session.agent_status,
                    AgentStatus::Working | AgentStatus::NeedsYou
                );
                match is_here && !session.archived {
                    true => drop(self.sessions.insert(session.id, Arc::clone(session))),
                    false => drop(self.sessions.remove(&session.id)),
                }
            }
            BusEvent::SessionDeleted(gone) => {
                self.sessions.remove(gone);
                self.cards.retain(|_, card| card.session_id != *gone);
            }
            BusEvent::QueueTask(task) => match is_at_work(task.step) {
                true => drop(self.tasks.insert(task.id, task.session_id)),
                false => drop(self.tasks.remove(&task.id)),
            },
            BusEvent::QueueTaskRemoved(gone) => drop(self.tasks.remove(gone)),
            BusEvent::Trace(row) => match number_of(row) {
                Some((number, true)) => drop(self.cards.insert(number.to_owned(), Arc::clone(row))),
                Some((number, false)) => drop(self.cards.remove(number)),
                None => {}
            },
            _ => {}
        }
    }

    fn first_card_of(&self, session: SessionId) -> Option<&Arc<TraceEvent>> {
        let own = self
            .cards
            .values()
            .filter(|card| card.session_id == session);
        own.min_by_key(|card| (card.started_at, card.id))
    }

    pub(crate) fn roll(&self, has_lost_its_agent: impl Fn(SessionId) -> bool) -> Roll {
        let mut counted = HashSet::new();
        let mut waits: Vec<(DateTime<Utc>, Waits)> = Vec::new();
        for session in self.sessions.values() {
            if has_lost_its_agent(session.id) {
                continue;
            }
            counted.insert(session.id);
            let card = self.first_card_of(session.id);
            if card.is_none() && session.agent_status == AgentStatus::Working {
                continue;
            }
            let since = card.map_or(session.updated_at, |card| card.started_at);
            let card = card.filter(|card| is_told_whole(card)).cloned();
            let session = Arc::clone(session);
            waits.push((since, Waits { session, card }));
        }
        let of_the_queue = self.tasks.values();
        let only_tasks =
            of_the_queue.filter(|session| !session.is_some_and(|it| counted.contains(&it)));
        let works = counted.len() - waits.len() + only_tasks.count();
        waits.sort_by_key(|(since, waits)| (*since, waits.session.id));
        let more = waits.len().saturating_sub(MOST_TOLD);
        waits.truncate(MOST_TOLD);
        Roll {
            works,
            waits: waits.into_iter().map(|(_, waits)| waits).collect(),
            more,
        }
    }
}

#[cfg(test)]
mod tests;
