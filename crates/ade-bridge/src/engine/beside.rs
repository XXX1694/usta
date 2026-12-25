use std::sync::Arc;

use ade_core::{Beside, BusEvent, EventBus};

use super::Live;
use crate::agent::Agent;

impl Live {
    pub(super) fn speaks_beside(
        &self,
        by: &Agent,
        last: Option<&str>,
        worked: bool,
        bus: &EventBus,
    ) {
        let Agent::Sub(id) = by else {
            return;
        };
        let said = last.map(str::trim).unwrap_or_default();
        if worked || said.is_empty() || self.crew.has_a_kind(id) {
            return;
        }
        let beside = Beside {
            agent: id.clone(),
            text: said.to_owned(),
        };
        bus.publish(BusEvent::Beside(self.session.id, Arc::new(beside)));
    }
}
