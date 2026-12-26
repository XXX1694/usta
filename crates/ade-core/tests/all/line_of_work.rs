use std::sync::Arc;

use ade_core::{
    Checkpoint, Ended, GO_ON, GateStatus, LineOfWork, MOST_REQUESTS, Moment, Proof, ProvenChange,
    ProvenCheck, SessionId, Stage, Stood, TraceEvent, TraceKind, TracePayload,
};
use chrono::{DateTime, TimeDelta, Utc};

pub struct Tale {
    pub session: SessionId,
    pub events: Vec<TraceEvent>,
    second: i64,
}

fn at(second: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_750_000_000, 0).unwrap() + TimeDelta::seconds(second)
}

impl Tale {
    pub fn begins() -> Self {
        Self {
            session: SessionId::new(),
            events: Vec::new(),
            second: 0,
        }
    }

    fn happens(&mut self, kind: TraceKind, summary: &str, payload: TracePayload) -> &TraceEvent {
        self.second += 60;
        let event = TraceEvent::new(self.session, Stage::Direct, "claude", kind, summary)
            .with_payload(payload)
            .with_timestamps(at(self.second), Some(at(self.second + 5)));
        self.events.push(event);
        self.events.last().unwrap()
    }

    pub fn asks(&mut self, words: &str) -> &TraceEvent {
        let text = words.to_owned();
        self.happens(TraceKind::Prompt, words, TracePayload::Text { text })
    }

    pub fn edits(&mut self, path: &str, added: u32, removed: u32) {
        let name = path.rsplit('/').next().unwrap();
        let summary = format!("Edit {name} (+{added} −{removed})");
        let payload = TracePayload::FileEdit {
            path: path.to_owned(),
            added,
            removed,
            diff: "+a line\n".repeat(200),
        };
        self.happens(TraceKind::FileEdit, &summary, payload);
    }

    pub fn checks(&mut self, check: &str, passed: bool) {
        let (status, ended) = match passed {
            true => (GateStatus::Passed, Ended::Passed),
            false => (GateStatus::Failed, Ended::Failed),
        };
        let payload = TracePayload::Gate {
            check: check.to_owned(),
            command: format!("make {check}"),
            status,
            output: "a line of the output\n".repeat(100),
            ended: Some(ended),
        };
        self.happens(TraceKind::GateCheck, &format!("{check}: told"), payload);
    }

    pub fn runs(&mut self, command: &str, output: &str) {
        let payload = TracePayload::Command {
            command: command.to_owned(),
            exit_code: Some(0),
            output: output.to_owned(),
        };
        self.happens(TraceKind::Command, command, payload);
    }

    pub fn goes_back(&mut self, to: i64) -> i64 {
        let before = self.second + 61;
        let payload = TracePayload::WentBack {
            to: at(to),
            before: Checkpoint {
                id: before.to_string(),
                note: String::new(),
                taken_at: at(before),
                left_out: Vec::new(),
                late: false,
                moment: Moment::Saved,
            },
        };
        self.happens(TraceKind::ToolCall, "Возврат", payload);
        before
    }

    pub fn asked_at(&self, request: usize) -> i64 {
        let asked = self.events.iter().filter(|it| it.kind == TraceKind::Prompt);
        let asked = asked.map(|it| it.started_at).nth(request).unwrap();
        (asked - at(0)).num_seconds()
    }

    pub fn line(&self) -> LineOfWork {
        let mut line = LineOfWork::default();
        self.events.iter().for_each(|event| {
            line.hears(event);
        });
        line
    }
}

pub fn drawn(line: &LineOfWork) -> String {
    let signs = line.requests().iter().map(|request| {
        if request.is_undone {
            return 'x';
        }
        match request.stood() {
            Stood::Said => '.',
            Stood::NotChecked => 'o',
            Stood::Passed => '+',
            Stood::Fell => '!',
        }
    });
    signs.collect()
}

fn told(tell: impl FnOnce(&mut Tale)) -> String {
    let mut tale = Tale::begins();
    tell(&mut tale);
    drawn(&tale.line())
}

fn four(tale: &mut Tale) {
    for number in 0..4 {
        tale.asks(&format!("Step {number}"));
        tale.edits("lib/cart.rs", 3, 1);
        tale.checks("tests", number != 3);
    }
}

#[test]
fn a_request_shows_what_came_of_it() {
    assert_eq!(told(|_| {}), "");
    assert_eq!(
        told(|tale| {
            tale.asks("Why does the total jump?");
        }),
        "."
    );
    let edited = |tale: &mut Tale| {
        tale.asks("Add coupons");
        tale.edits("lib/cart.rs", 3, 1);
    };
    assert_eq!(told(edited), "o");
    let passed = |tale: &mut Tale| {
        edited(tale);
        tale.checks("tests", true);
    };
    assert_eq!(told(passed), "+");
    let edited_again = |tale: &mut Tale| {
        passed(tale);
        tale.edits("lib/cart.rs", 1, 1);
    };
    assert_eq!(told(edited_again), "o", "a pass before the last edit");
    let one_of_two = |tale: &mut Tale| {
        passed(tale);
        tale.checks("lint", false);
    };
    assert_eq!(told(one_of_two), "!");
    let mended = |tale: &mut Tale| {
        one_of_two(tale);
        tale.checks("lint", true);
    };
    assert_eq!(told(mended), "+", "the last word of each check");
    let only_checked = |tale: &mut Tale| {
        tale.asks("Is it green?");
        tale.checks("tests", true);
    };
    assert_eq!(told(only_checked), "+");
}

#[test]
fn a_word_of_usta_goes_on_with_the_request_before_it() {
    let drawn = told(|tale| {
        tale.asks("Add coupons");
        tale.edits("lib/cart.rs", 3, 1);
        tale.asks(GO_ON);
        tale.checks("tests", true);
    });
    assert_eq!(drawn, "+");
}

#[test]
fn files_that_went_back_put_the_requests_out_and_on_again() {
    let mut tale = Tale::begins();
    four(&mut tale);
    assert_eq!(drawn(&tale.line()), "+++!");
    let third = tale.asked_at(2);
    let before = tale.goes_back(third - 1);
    assert_eq!(drawn(&tale.line()), "++xx", "also the red one");
    tale.goes_back(before);
    assert_eq!(drawn(&tale.line()), "+++!", "the return is undone");

    let mut tale = Tale::begins();
    four(&mut tale);
    tale.goes_back(tale.asked_at(3));
    tale.goes_back(tale.asked_at(1));
    assert_eq!(drawn(&tale.line()), "+xxx", "further back");
    tale.asks("Another way");
    tale.edits("lib/cart.rs", 2, 0);
    assert_eq!(drawn(&tale.line()), "+xxxo");
    tale.asks("And a test");
    tale.goes_back(tale.asked_at(5));
    assert_eq!(drawn(&tale.line()), "+xxxox", "to what was asked since");
}

#[test]
fn facts_may_come_in_any_order_and_twice() {
    let mut tale = Tale::begins();
    four(&mut tale);
    tale.goes_back(tale.asked_at(2));
    let whole = tale.line();
    for turn in 0..tale.events.len() {
        let mut events = tale.events.clone();
        events.rotate_left(turn);
        let mut line = LineOfWork::default();
        for event in events.iter().chain(&tale.events) {
            line.hears(event);
        }
        assert_eq!(drawn(&line), drawn(&whole), "from {turn}");
        let changes = |line: &LineOfWork| -> Vec<_> {
            line.requests().iter().map(|it| it.change()).collect()
        };
        assert_eq!(changes(&line), changes(&whole), "from {turn}");
        let mut joined = LineOfWork::default();
        for event in &tale.events[turn..] {
            joined.hears(event);
        }
        joined.joins(tale.session, whole.clone());
        assert_eq!(drawn(&joined), drawn(&whole), "joined from {turn}");
    }
}

#[test]
fn the_same_fact_is_no_news() {
    let mut tale = Tale::begins();
    four(&mut tale);
    let mut line = tale.line();
    let revision = line.revision();
    for event in &tale.events {
        assert!(!line.hears(event));
    }
    assert_eq!(line.revision(), revision);
}

#[test]
fn a_line_keeps_the_last_requests() {
    let mut tale = Tale::begins();
    for number in 0..MOST_REQUESTS + 5 {
        tale.asks(&format!("Step {number}"));
    }
    let line = tale.line();
    assert_eq!(line.requests().len(), MOST_REQUESTS);
    assert_eq!(line.requests()[0].words, "Step 5");
}

#[test]
fn a_request_tells_its_files_its_check_and_its_commit() {
    let mut tale = Tale::begins();
    tale.asks("Add  coupons\nto the cart");
    tale.edits("lib/cart.rs", 3, 1);
    tale.edits("lib/cart.rs", 4, 0);
    tale.edits("test/cart.rs", 10, 0);
    tale.edits("lib/total.rs", 1, 2);
    tale.checks("tests", true);
    tale.runs("git commit -m x", "[main 1b00913] feat: coupons\n 3 files");
    tale.asks("Thanks");
    tale.runs("git commit -qm x", "");
    let line = tale.line();
    let [first, second] = line.requests() else {
        panic!("{line:?}");
    };
    assert_eq!(first.words, "Add coupons to the cart");
    assert_eq!(first.change(), (2, 18, 3));
    assert_eq!(first.said().as_deref(), Some("Tests passed."));
    assert_eq!(first.commit(), Some(Some("feat: coupons")));
    assert_eq!(second.change(), (0, 0, 0));
    assert_eq!(second.said(), None);
    assert_eq!(second.commit(), Some(None), "a quiet one has no words");
}

fn proof(tale: &Tale, request: usize, checked: Option<bool>) -> Arc<Proof> {
    let began = at(tale.asked_at(request));
    let mut proof = Proof::begins(tale.session, "", began);
    proof.changes.push(ProvenChange {
        path: "lib/cart.rs".to_owned(),
        added: 7,
        removed: 2,
    });
    proof.ran.extend(checked.map(|passed| ProvenCheck {
        name: String::new(),
        command: "flutter test".to_owned(),
        passed,
        ended: None,
        at: began,
        started_at: began,
        is_outdated: false,
        is_from_earlier: false,
        suites: Vec::new(),
        is_part: false,
    }));
    Arc::new(proof)
}

#[test]
fn a_proof_knows_what_the_agent_ran_itself() {
    let mut tale = Tale::begins();
    for number in 0..3 {
        tale.asks(&format!("Step {number}"));
        tale.edits("lib/cart.rs", 3, 1);
    }
    let mut line = tale.line();
    assert_eq!(drawn(&line), "ooo");
    assert!(line.proves(&proof(&tale, 0, Some(true))));
    assert!(line.proves(&proof(&tale, 1, Some(false))));
    assert_eq!(drawn(&line), "+!o");
    assert!(!line.proves(&proof(&tale, 1, Some(false))), "no news");
    let mut aged = Proof::clone(&proof(&tale, 0, Some(true)));
    aged.may_have_changed(at(10_000));
    assert!(line.proves(&Arc::new(aged)));
    assert_eq!(drawn(&line), "o!o", "a person edited after the pass");
    assert_eq!(line.requests()[0].change(), (1, 7, 2));
}
