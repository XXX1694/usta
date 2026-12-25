use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Ended, GateStatus, Proof, TaskSession, TraceEvent, TraceKind,
    TracePayload,
};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::pointer::{bounds, click_on};
use crate::support::{feed, frame, open, open_session, project, session, trace};

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    asked: TraceEvent,
    cx: &'a mut VisualTestContext,
}

fn prompt(of: &TaskSession) -> TraceEvent {
    let text = "Add coupons".to_owned();
    let event = trace(of, TraceKind::Prompt, "Add coupons");
    event.with_payload(TracePayload::Text { text }).finished()
}

fn desk(cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1000.), px(700.)));
    let harbor = project("harbor_app");
    let ready = session(&harbor, "Coupons", AgentStatus::ReadyForReview);
    let asked = prompt(&ready);
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(ready.clone())),
        BusEvent::Trace(Arc::new(asked.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, ready.id);
    Desk {
        shell,
        session: ready,
        asked,
        cx,
    }
}

impl Desk<'_> {
    fn proof(&self, ended: Ended) -> Proof {
        let mut proof = Proof::begins(self.session.id, "Add coupons", self.asked.started_at);
        let edit = TracePayload::FileEdit {
            path: "src/coupons.rs".to_owned(),
            added: 2,
            removed: 0,
            diff: String::new(),
        };
        let check = TracePayload::Gate {
            check: "tests".to_owned(),
            command: "cargo test".to_owned(),
            status: match ended {
                Ended::Passed => GateStatus::Passed,
                _ => GateStatus::Failed,
            },
            output: String::new(),
            ended: Some(ended),
        };
        for (kind, payload) in [(TraceKind::FileEdit, edit), (TraceKind::GateCheck, check)] {
            let event = trace(&self.session, kind, "row").with_payload(payload);
            proof.hear(&event.finished());
        }
        proof
    }

    fn tells(&mut self, event: BusEvent) {
        feed(&self.shell, self.cx, vec![event]);
        frame(self.cx);
    }

    fn line(&mut self) -> Option<String> {
        let line = ids::proof_line(self.session.id);
        self.cx.update(|window, _| {
            let line = window.try_find(line)?;
            line.label().map(ToString::to_string)
        })
    }
}

#[gpui_kit::test]
fn a_turn_that_rests_says_what_was_checked(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    assert_eq!(desk.line(), None, "nobody knows yet");
    let proof = desk.proof(Ended::Passed);
    desk.tells(BusEvent::Proof(Arc::new(proof)));
    let line = "Proof: Tests passed. Nothing changed since.";
    assert_eq!(desk.line().as_deref(), Some(line));
    assert!(bounds(desk.cx, ids::proof_told(desk.session.id)).is_none());

    let place = bounds(desk.cx, ids::proof_line(desk.session.id)).unwrap();
    click_on(desk.cx, place.center());
    frame(desk.cx);
    assert!(bounds(desk.cx, ids::proof_told(desk.session.id)).is_some());

    let again = prompt(&desk.session);
    desk.tells(BusEvent::Trace(Arc::new(again)));
    assert_eq!(desk.line(), None, "a new turn has no proof yet");
}

#[gpui_kit::test]
fn what_failed_is_told_first(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let proof = desk.proof(Ended::Failed);
    desk.tells(BusEvent::Proof(Arc::new(proof)));
    assert_eq!(desk.line().as_deref(), Some("Proof: Tests failed."));
}

#[gpui_kit::test]
fn a_session_at_work_shows_no_proof_of_the_last_turn(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let proof = desk.proof(Ended::Passed);
    desk.tells(BusEvent::Proof(Arc::new(proof)));
    let mut working = desk.session.clone();
    working.agent_status = AgentStatus::Working;
    desk.tells(BusEvent::Session(Arc::new(working)));
    assert_eq!(desk.line(), None);
}
