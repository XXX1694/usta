use std::sync::Arc;

use ade_core::{BusEvent, EventBus, Whisper};

use super::Live;
use crate::agent::Agent;

impl Live {
    pub(super) fn whispers(&self, by: &Agent, last: Option<&str>, worked: bool, bus: &EventBus) {
        let Agent::Sub(id) = by else {
            return;
        };
        let said = last.map(str::trim).unwrap_or_default();
        if worked || said.is_empty() || self.crew.has_a_kind(id) {
            return;
        }
        let whisper = Whisper {
            agent: id.clone(),
            text: said.to_owned(),
        };
        bus.publish(BusEvent::Whisper(self.session.id, Arc::new(whisper)));
    }
}
