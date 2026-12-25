use std::cell::RefCell;
use std::collections::HashMap;

use ade_core::{EventId, GateStatus, RowKind, SessionId, Timeline, TimelineItem, TracePayload};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Files {
    #[default]
    Unknown,
    Edited,
    Untouched,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    pub files: Files,
    pub has_run_something: bool,
    pub passed: Vec<String>,
    pub failed: Vec<String>,
}

impl Turn {
    pub fn of(timeline: &Timeline) -> Self {
        let mut turn = Self::default();
        let mut has_edited = false;
        for item in timeline.items().iter().rev() {
            match item {
                TimelineItem::Prompt(_) => {
                    turn.files = Files::Untouched;
                    break;
                }
                TimelineItem::Row(row) => {
                    for event in row.events() {
                        match RowKind::of(event) {
                            Some(RowKind::Edit) => has_edited = true,
                            Some(RowKind::Read | RowKind::Search) => {}
                            _ => turn.has_run_something = true,
                        }
                    }
                }
                TimelineItem::Subagent(_) => turn.has_run_something = true,
                TimelineItem::Gate(event) => turn.checked(&event.payload),
                _ => {}
            }
        }
        if has_edited {
            turn.files = Files::Edited;
        }
        turn.passed.reverse();
        turn.failed.reverse();
        turn
    }

    fn checked(&mut self, payload: &TracePayload) {
        let TracePayload::Gate { check, status, .. } = payload else {
            return;
        };
        let is_known = [&self.passed, &self.failed]
            .iter()
            .any(|names| names.contains(check));
        let names = match status {
            _ if is_known => return,
            GateStatus::Passed => &mut self.passed,
            GateStatus::Failed => &mut self.failed,
            _ => return,
        };
        names.push(check.clone());
    }
}

type Mark = (usize, u64, Option<EventId>);

#[derive(Debug, Default)]
pub(crate) struct Turns(RefCell<HashMap<SessionId, (Mark, Turn)>>);

fn mark_of(timeline: &Timeline) -> Mark {
    let last = timeline.items().last().map(TimelineItem::key);
    (timeline.len(), timeline.trimmed(), last)
}

impl Turns {
    pub(crate) fn of(&self, session: SessionId, timeline: &Timeline) -> Turn {
        let mark = mark_of(timeline);
        let mut known = self.0.borrow_mut();
        match known.get(&session) {
            Some((at, turn)) if *at == mark => turn.clone(),
            _ => {
                let turn = Turn::of(timeline);
                known.insert(session, (mark, turn.clone()));
                turn
            }
        }
    }

    pub(crate) fn forget(&self, session: SessionId) {
        self.0.borrow_mut().remove(&session);
    }
}
