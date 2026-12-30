use std::sync::Arc;

use ade_core::{BusEvent, TaskSession, time};

use super::{Change, CockpitState, was_cut_off};
use crate::cockpit::groups::HomeKey;
use crate::cockpit::ways::Ways;

impl CockpitState {
    pub fn cut_off(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        let cut = self.sessions.iter().filter(|session| was_cut_off(session));
        cut.filter(|session| !self.ways.stands_behind(session.id))
    }

    pub fn section_of(&self, session: &TaskSession) -> HomeKey {
        let own = HomeKey::of(session);
        let is_at_rest = matches!(own, HomeKey::Review | HomeKey::Idle);
        let may_tell = is_at_rest && self.is_open(session) && !session.waits_for_time(time::now());
        if !may_tell {
            return own;
        }
        match self.moods.get(&session.id) {
            Some(mood) => mood.section(),
            None if self.fell.contains(&session.id) => HomeKey::NeedsYou,
            None if self.asks.contains(&session.id) => HomeKey::NeedsYou,
            None => own,
        }
    }

    pub fn ways(&self) -> &Ways {
        &self.ways
    }

    pub fn apply(&mut self, event: &BusEvent, changes: &mut Vec<Change>) {
        let is_of_a_group = self.ways.hears(event);
        if let BusEvent::Variants(group) = event {
            let tasks = group.variants.iter().map(|variant| variant.task);
            let known = self.queue.gives_away(tasks);
            known.into_iter().for_each(|task| self.ways.takes(task));
        }
        if !is_of_a_group {
            self.takes(event, changes);
        }
        let is_of_a_session = matches!(event, BusEvent::Session(_) | BusEvent::ProjectRemoved(_));
        if is_of_a_group || is_of_a_session {
            self.ways.looks_again(&self.sessions);
        }
        if is_of_a_group {
            changes.push(Change::Ways);
        }
    }
}

#[cfg(test)]
impl CockpitState {
    pub(crate) fn after(events: impl IntoIterator<Item = BusEvent>) -> Self {
        let mut state = Self::default();
        for event in events {
            state.apply(&event, &mut Vec::new());
        }
        state
    }
}
