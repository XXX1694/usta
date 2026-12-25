use ade_core::{GateStatus, TaskSession, Timeline, TimelineItem, TracePayload};

use crate::cockpit::{Awaited, Cockpit, Link};

const LOOKS_BACK: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Around {
    pub(crate) awaited: Option<Awaited>,
    pub is_open: bool,
    pub starts: bool,
    pub queued: usize,
    pub asks_in_the_terminal: bool,
    pub checks: Vec<String>,
    pub approved: Vec<String>,
}

fn checks_that_ended(timeline: &Timeline, how: GateStatus) -> Vec<String> {
    let items = timeline.items().iter().rev().take(LOOKS_BACK);
    let of_the_turn = items.take_while(|item| !matches!(item, TimelineItem::Prompt(_)));
    let gates = of_the_turn
        .skip_while(|item| !matches!(item, TimelineItem::Gate(_)))
        .map_while(|item| match item {
            TimelineItem::Gate(event) => Some(&event.payload),
            _ => None,
        });
    let mut names: Vec<String> = gates
        .filter_map(|payload| match payload {
            TracePayload::Gate { check, status, .. } if *status == how => Some(check.clone()),
            _ => None,
        })
        .collect();
    names.reverse();
    names
}

impl Around {
    pub fn of(session: &TaskSession, cockpit: &Cockpit) -> Self {
        let state = cockpit.state();
        let timeline = state.timeline(session.id);
        let how = session.gate_status;
        let has_ended = matches!(how, GateStatus::Failed | GateStatus::Passed);
        let checks = timeline.filter(|_| has_ended && !session.main_agent_works());
        let asks_in_the_terminal = timeline
            .and_then(Timeline::awaiting_user)
            .is_some_and(waits_in_the_terminal);
        let approved = session.project_id.map(|id| cockpit.approved_checks(id));
        let approved = approved.unwrap_or_default().iter();
        Self {
            awaited: state.awaited(session),
            is_open: state.is_open(session),
            starts: cockpit.agent_link(session) == Link::Starting,
            queued: cockpit.queued_for(session.id),
            asks_in_the_terminal,
            checks: checks.map_or_else(Vec::new, |timeline| checks_that_ended(timeline, how)),
            approved: approved.map(|check| check.name.clone()).collect(),
        }
    }
}

fn waits_in_the_terminal(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Permission(event) | TimelineItem::Question(event) => {
            event.waits_in_terminal()
        }
        _ => false,
    }
}
