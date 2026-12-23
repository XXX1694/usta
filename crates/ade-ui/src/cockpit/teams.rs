use std::collections::HashMap;

use ade_core::{SessionId, Team, Teams, TraceEvent, time};

use super::Cockpit;

#[derive(Debug, Default)]
pub(super) struct TeamsOf(HashMap<SessionId, Teams>);

impl TeamsOf {
    pub(super) fn of(&self, session: SessionId) -> Option<&Team> {
        self.0
            .get(&session)?
            .latest()
            .filter(|team| !team.is_empty())
    }

    pub(super) fn hear(&mut self, event: &TraceEvent) {
        self.0.entry(event.session_id).or_default().hear(event);
    }

    pub(super) fn hear_again(&mut self, stored: &[TraceEvent]) {
        stored.iter().for_each(|event| self.hear(event));
    }

    pub(super) fn rests(&mut self, session: SessionId) {
        if let Some(teams) = self.0.get_mut(&session) {
            teams.let_go(time::now());
        }
    }

    pub(super) fn forget(&mut self, session: SessionId) {
        self.0.remove(&session);
    }
}

impl Cockpit {
    pub fn team(&self) -> Option<&Team> {
        self.state().team(self.selected()?)
    }
}
