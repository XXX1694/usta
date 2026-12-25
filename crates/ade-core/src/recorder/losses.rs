use std::collections::{HashMap, HashSet};

use ade_words::{self as say, Tongue};
use chrono::{DateTime, Utc};

use crate::bus::BusEvent;
use crate::ids::{EventId, SessionId};
use crate::session::Stage;
use crate::time;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

const USTA: &str = "Usta";

struct Lost {
    row: EventId,
    since: DateTime<Utc>,
    lines: HashSet<EventId>,
    is_news: bool,
}

impl Lost {
    fn begins_now() -> Self {
        Self {
            row: EventId::new(),
            since: time::now(),
            lines: HashSet::new(),
            is_news: false,
        }
    }

    fn told(&self, session: SessionId) -> TraceEvent {
        let lines = self.lines.len();
        let (told, text) = say::said_in(Tongue::English, || {
            let told = say::losses::a_part_is_not_saved();
            (told, say::losses::lines_not_saved(lines))
        });
        TraceEvent::new(session, Stage::Direct, USTA, TraceKind::Error, told)
            .with_id(self.row)
            .with_payload(TracePayload::Text { text })
            .with_timestamps(self.since, Some(self.since))
    }
}

#[derive(Default)]
pub(super) struct Losses {
    sessions: HashMap<SessionId, Lost>,
}

impl Losses {
    pub(super) fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }

    pub(super) fn add(&mut self, event: &BusEvent) {
        let BusEvent::Trace(row) = event else {
            return;
        };
        let lost = self
            .sessions
            .entry(row.session_id)
            .or_insert_with(Lost::begins_now);
        if lost.row != row.id {
            lost.is_news |= lost.lines.insert(row.id);
        }
    }

    pub(super) fn comes_again(&mut self, event: &BusEvent) {
        match event {
            BusEvent::Trace(row) => {
                if let Some(lost) = self.sessions.get_mut(&row.session_id) {
                    lost.is_news |= lost.lines.remove(&row.id);
                }
            }
            BusEvent::SessionDeleted(gone) => {
                self.sessions.remove(gone);
            }
            _ => {}
        }
    }

    pub(super) fn news(&mut self) -> Vec<TraceEvent> {
        self.sessions
            .iter_mut()
            .filter(|(_, lost)| lost.is_news && !lost.lines.is_empty())
            .map(|(session, lost)| {
                lost.is_news = false;
                lost.told(*session)
            })
            .collect()
    }
}
