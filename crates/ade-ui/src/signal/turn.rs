use std::cell::RefCell;
use std::collections::HashMap;

use ade_core::{
    EventId, GateStatus, ProvenCheck, RowKind, SessionId, Timeline, TimelineItem, TracePayload,
    enclosed, leaves_the_proof_as_it_was,
};
use chrono::{DateTime, Utc};

use super::question::{asked, ends_with_a_question};
use crate::trouble::GO_ON;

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
    pub ends_with_a_question: bool,
    pub asked_at: Option<DateTime<Utc>>,
    pub passed: Vec<String>,
    pub failed: Vec<String>,
}

fn said_last<T>(timeline: &Timeline, read: impl Fn(&str) -> T) -> Option<T> {
    let mut last = timeline.items().iter().rev();
    let last = last.find(|item| !matches!(item, TimelineItem::Gate(_)));
    let Some(TimelineItem::Text(event)) = last else {
        return None;
    };
    Some(match &event.payload {
        TracePayload::Text { text } => read(text),
        _ => read(&event.said()),
    })
}

pub(crate) fn asked_at_the_end(timeline: &Timeline) -> Option<String> {
    said_last(timeline, asked).flatten()
}

impl Turn {
    pub fn of(timeline: &Timeline) -> Self {
        let mut turn = Self::default();
        let mut has_edited = false;
        turn.ends_with_a_question = said_last(timeline, ends_with_a_question).unwrap_or_default();
        for item in timeline.items().iter().rev() {
            match item {
                TimelineItem::Prompt(event) => {
                    turn.files = Files::Untouched;
                    turn.asked_at = Some(event.started_at);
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

type Known<T> = RefCell<HashMap<SessionId, (Mark, T)>>;

#[derive(Debug, Default)]
pub(crate) struct Turns {
    turns: Known<Turn>,
    requests: Known<Option<String>>,
    edits: Known<bool>,
    worked: Known<Option<DateTime<Utc>>>,
}

fn kept<T: Clone>(
    known: &Known<T>,
    (session, timeline): (SessionId, &Timeline),
    mark: Mark,
    read: impl FnOnce(&Timeline) -> T,
) -> T {
    let mut known = known.borrow_mut();
    match known.get(&session) {
        Some((at, told)) if *at == mark => told.clone(),
        _ => {
            let told = read(timeline);
            known.insert(session, (mark, told.clone()));
            told
        }
    }
}

fn goes_on(asked: &TracePayload) -> bool {
    matches!(asked, TracePayload::Text { text } if text == GO_ON)
}

fn last_request(timeline: &Timeline) -> Option<String> {
    let mut items = timeline.items().iter().rev();
    let asked = items.find_map(|item| match item {
        TimelineItem::Prompt(event) => Some(&event.payload).filter(|asked| !goes_on(asked)),
        _ => None,
    })?;
    let TracePayload::Text { text } = asked else {
        return None;
    };
    let told = enclosed::told(text);
    let mut lines = told.lines().map(str::trim);
    lines.find(|line| !line.is_empty()).map(str::to_owned)
}

fn does_something(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Row(row) => row.events().iter().any(|event| {
            let only_reads = matches!(RowKind::of(event), Some(RowKind::Read | RowKind::Search));
            !only_reads && !leaves_the_proof_as_it_was(event)
        }),
        TimelineItem::Subagent(_) => true,
        _ => false,
    }
}

fn last_worked(timeline: &Timeline) -> Option<DateTime<Utc>> {
    let mut has_worked = false;
    let mut items = timeline.items().iter().rev();
    items.find_map(|item| match item {
        TimelineItem::Prompt(event) => has_worked.then_some(event.started_at),
        item => {
            has_worked |= does_something(item);
            None
        }
    })
}

pub(crate) fn has_passed_since(timeline: &Timeline, at: DateTime<Utc>) -> bool {
    let items = timeline.items().iter().rev();
    let mut turn = items.take_while(|item| !matches!(item, TimelineItem::Prompt(_)));
    turn.any(|item| {
        let TimelineItem::Gate(event) = item else {
            return false;
        };
        let TracePayload::Gate {
            check,
            status: GateStatus::Passed,
            output,
            ..
        } = &event.payload
        else {
            return false;
        };
        event.started_at > at && *output != ProvenCheck::not_run_again(check)
    })
}

fn mark_of(timeline: &Timeline) -> Mark {
    let last = timeline.items().last().map(TimelineItem::key);
    (timeline.len(), timeline.trimmed(), last)
}

impl Turns {
    pub(crate) fn of(&self, session: SessionId, timeline: &Timeline) -> Turn {
        let mark = mark_of(timeline);
        kept(&self.turns, (session, timeline), mark, Turn::of)
    }

    pub(crate) fn last_request(&self, session: SessionId, timeline: &Timeline) -> Option<String> {
        let mark = mark_of(timeline);
        kept(&self.requests, (session, timeline), mark, last_request)
    }

    pub(crate) fn last_worked(
        &self,
        session: SessionId,
        timeline: &Timeline,
    ) -> Option<DateTime<Utc>> {
        let mark = mark_of(timeline);
        kept(&self.worked, (session, timeline), mark, last_worked)
    }

    pub(crate) fn has_edited(&self, session: SessionId, timeline: &Timeline) -> bool {
        let mark = (0, timeline.outputs_revision(), None);
        kept(&self.edits, (session, timeline), mark, |timeline| {
            timeline.edited_count() > 0
        })
    }

    pub(crate) fn forget(&self, session: SessionId) {
        self.turns.borrow_mut().remove(&session);
        self.requests.borrow_mut().remove(&session);
        self.edits.borrow_mut().remove(&session);
        self.worked.borrow_mut().remove(&session);
    }
}
