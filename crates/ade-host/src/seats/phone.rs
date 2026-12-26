use std::sync::Arc;

use ade_core::{AgentKind, SessionId};
use ade_terminal::reading::Reading;
use chrono::{DateTime, Utc};

use super::{Seat, Seats, held};
use crate::launch::{About, From, PHONE_IS_OFF};

impl Seat {
    pub(crate) fn began(&self) -> DateTime<Utc> {
        self.began
    }

    pub(crate) fn reading(&self) -> Reading {
        self.page().emulator.reading()
    }

    fn from(&self) -> Option<About> {
        serde_json::from_value(self.about.clone()).ok()
    }

    fn is_the_agent(&self) -> bool {
        let from = self.from().map(|about| about.from);
        matches!(from, Some(From::Agent(AgentKind::Claude, _)))
    }

    pub(crate) fn was_started_without_the_phone(&self) -> bool {
        let about = self.from();
        about.is_some_and(|about| about.args.iter().any(|arg| arg.contains(PHONE_IS_OFF)))
    }

    pub(crate) fn draft(&self) -> Option<String> {
        self.page().emulator.draft()
    }

    pub(crate) fn pastes_for_the_person(&self, command: &str) -> bool {
        let pasted = self.page().emulator.pasted(command);
        self.types_for_the_person(pasted)
    }
}

impl Seats {
    pub(crate) fn agent_of(&self, session: SessionId) -> Option<Arc<Seat>> {
        let is_it = |seat: &&Arc<Seat>| {
            seat.session == Some(session) && seat.is_live() && seat.is_the_agent()
        };
        held(&self.all).values().rev().find(is_it).cloned()
    }
}
