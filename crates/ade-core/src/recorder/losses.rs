use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};

use crate::bus::BusEvent;
use crate::ids::{EventId, SessionId};
use crate::session::Stage;
use crate::time;
use crate::trace::{TraceEvent, TraceKind, TracePayload};

const USTA: &str = "Usta";
const UNSAVED: &str = "A part of this chat is not saved";
const SAVED: &str = "This chat is saved again";

struct Lost {
    row: EventId,
    since: DateTime<Utc>,
    lines: HashSet<EventId>,
    is_itself: bool,
    is_news: bool,
    was_told: bool,
}

impl Lost {
    fn begins_now() -> Self {
        Self {
            row: EventId::new(),
            since: time::now(),
            lines: HashSet::new(),
            is_itself: false,
            is_news: false,
            was_told: false,
        }
    }

    fn is_nothing(&self) -> bool {
        self.lines.is_empty() && !self.is_itself
    }

    fn words(&self) -> (&'static str, String) {
        if self.is_nothing() {
            let text = "What Usta could not save before came again and is written.";
            return (SAVED, text.to_owned());
        }
        let text = match self.lines.len() {
            _ if self.is_itself => "Usta could not save this session itself. It may be missing \
                                    from the list after a restart."
                .to_owned(),
            1 => "Usta could not save 1 line of this chat. It will be missing after a restart."
                .to_owned(),
            many => format!(
                "Usta could not save {many} lines of this chat. They will be missing after a \
                 restart."
            ),
        };
        (UNSAVED, text)
    }

    fn told(&self, session: SessionId) -> TraceEvent {
        let (headline, text) = self.words();
        let kind = match self.is_nothing() {
            true => TraceKind::Message,
            false => TraceKind::Error,
        };
        TraceEvent::new(session, Stage::Direct, USTA, kind, headline)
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

    fn of(&mut self, session: SessionId) -> &mut Lost {
        self.sessions
            .entry(session)
            .or_insert_with(Lost::begins_now)
    }

    pub(super) fn add(&mut self, event: &BusEvent) {
        match event {
            BusEvent::Trace(row) => {
                let lost = self.of(row.session_id);
                if lost.row != row.id {
                    lost.is_news |= lost.lines.insert(row.id);
                }
            }
            BusEvent::Session(session) => {
                let lost = self.of(session.id);
                lost.is_news |= !std::mem::replace(&mut lost.is_itself, true);
            }
            _ => {}
        }
    }

    pub(super) fn comes_again(&mut self, event: &BusEvent) {
        match event {
            BusEvent::Trace(row) => {
                if let Some(lost) = self.sessions.get_mut(&row.session_id) {
                    lost.is_news |= lost.lines.remove(&row.id);
                }
            }
            BusEvent::Session(session) => {
                if let Some(lost) = self.sessions.get_mut(&session.id) {
                    lost.is_news |= std::mem::take(&mut lost.is_itself);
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
            .filter(|(_, lost)| lost.is_news && (lost.was_told || !lost.is_nothing()))
            .map(|(session, lost)| {
                (lost.is_news, lost.was_told) = (false, true);
                lost.told(*session)
            })
            .collect()
    }
}
