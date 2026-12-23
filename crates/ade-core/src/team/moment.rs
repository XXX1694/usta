use std::cmp::Ordering;
use std::sync::Arc;

use chrono::{DateTime, Utc};

use super::entry::Entry;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Closes,
    Whole,
    Opens,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub at: DateTime<Utc>,
    pub part: Part,
    pub entry: Arc<Entry>,
}

impl Moment {
    fn order(&self, other: &Self) -> Ordering {
        let key = |it: &Self| (it.at, it.part, it.entry.id);
        key(self).cmp(&key(other))
    }
}

pub(super) fn moments(entries: &[Arc<Entry>]) -> Vec<Moment> {
    let mut all: Vec<Moment> = Vec::with_capacity(entries.len() * 2);
    for entry in entries {
        let moment = |at, part| Moment {
            at,
            part,
            entry: Arc::clone(entry),
        };
        if entry.is_at_once() {
            all.push(moment(entry.from, Part::Whole));
            continue;
        }
        all.push(moment(entry.from, Part::Opens));
        all.extend(entry.until.map(|until| moment(until, Part::Closes)));
    }
    all.sort_by(Moment::order);
    all
}
