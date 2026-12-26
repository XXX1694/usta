use std::sync::Arc;

use ade_core::{BusEvent, TaskSession};

use super::{Change, CockpitState, was_cut_off};
use crate::cockpit::ways::Ways;

impl CockpitState {
    pub fn cut_off(&self) -> impl Iterator<Item = &Arc<TaskSession>> {
        let cut = self.sessions.iter().filter(|session| was_cut_off(session));
        cut.filter(|session| !self.ways.stands_behind(session.id))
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
