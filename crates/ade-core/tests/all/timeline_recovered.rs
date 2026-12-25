use ade_core::GateStatus::{self, Failed, NotRun, Passed};
use ade_core::{EventId, SessionId, Timeline, TraceKind, TracePayload};

use crate::common::rows::{event, push};

struct Told {
    session: SessionId,
    timeline: Timeline,
}

impl Told {
    fn new() -> Self {
        Self {
            session: SessionId::new(),
            timeline: Timeline::default(),
        }
    }

    fn ran(&mut self, check: &str, status: GateStatus) -> EventId {
        let gate = TracePayload::Gate {
            check: check.to_owned(),
            command: format!("make {check}"),
            status,
            output: String::new(),
            ended: None,
        };
        let row = event(self.session, TraceKind::GateCheck, check);
        let row = row.with_payload(gate).finished();
        let id = row.id;
        push(&mut self.timeline, row);
        id
    }

    fn recovered(&self) -> Option<EventId> {
        self.timeline.recovered().map(|event| event.id)
    }
}

#[test]
fn a_red_check_that_turns_green_is_a_victory_once() {
    let mut told = Told::new();
    told.ran("tests", Passed);
    assert_eq!(told.recovered(), None, "it was never red");
    told.ran("tests", Failed);
    assert_eq!(told.recovered(), None);
    let green = told.ran("tests", Passed);
    assert_eq!(told.recovered(), Some(green));
    told.ran("tests", Passed);
    assert_eq!(
        told.recovered(),
        Some(green),
        "green again is not a new one"
    );
}

#[test]
fn nothing_is_won_while_another_check_is_red() {
    let mut told = Told::new();
    told.ran("tests", Failed);
    told.ran("lint", Failed);
    told.ran("tests", Passed);
    assert_eq!(told.recovered(), None);
    told.ran("lint", NotRun);
    assert_eq!(
        told.recovered(),
        None,
        "a check that did not run is no news"
    );
    let green = told.ran("lint", Passed);
    assert_eq!(told.recovered(), Some(green));
}
