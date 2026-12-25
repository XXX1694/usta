use std::sync::Arc;

use chrono::{DateTime, Utc};

use super::entry::{Entry, What};
use crate::ids::EventId;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Party {
    You,
    Main,
    Member(EventId),
    Stranger(String),
}

impl Party {
    pub(super) fn of(key: Option<EventId>) -> Self {
        key.map_or(Party::Main, Party::Member)
    }

    pub fn is(&self, key: Option<EventId>) -> bool {
        match (self, key) {
            (Party::Member(one), Some(other)) => *one == other,
            (Party::Main, None) => true,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WordKind {
    Task,
    Message,
    Report,
    Ask,
    Fault,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub kind: WordKind,
    pub from: Party,
    pub to: Party,
    pub at: DateTime<Utc>,
    pub entry: Arc<Entry>,
}

impl Word {
    pub fn id(&self) -> EventId {
        self.entry.id
    }

    pub fn is_by_or_to(&self, key: Option<EventId>) -> bool {
        self.from.is(key) || self.to.is(key)
    }

    pub fn line(&self) -> &str {
        match &self.entry.what {
            What::Launch(launch) => match self.kind {
                WordKind::Task => &launch.task,
                _ => launch.said_back().unwrap_or_default(),
            },
            What::Letter(letter) => &letter.line,
            What::Report(report) => &report.text,
            What::Ask(ask) => &ask.what,
            What::Fault(fault) => &fault.why,
            What::Said(said) => said,
            What::Step(step) => &step.done.text,
        }
    }

    pub fn text(&self) -> &str {
        match &self.entry.what {
            What::Letter(letter) => &letter.text,
            _ => self.line(),
        }
    }

    pub fn is_lost(&self) -> bool {
        matches!(&self.entry.what, What::Letter(letter) if letter.delivery.is_lost())
    }
}
