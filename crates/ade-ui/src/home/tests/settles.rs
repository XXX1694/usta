use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, DiffStat, TaskSession};
use gpui_kit::TestAppContext;

use super::stands::asked_for;
use super::{Desk, RESTED, desk, edited, told};
use crate::evidence::tests::proof;

const A_PROOF_COMES_AFTER: usize = 30;
const LONG_AFTER: usize = 200;

fn proven(session: &TaskSession) -> BusEvent {
    let mut proof = proof("src/total.rs", true, false);
    proof.session_id = session.id;
    BusEvent::Proof(Arc::new(proof))
}

fn ends_a_turn(desk: &mut Desk<'_>) -> TaskSession {
    let mut session = desk.session("Widget timeline", AgentStatus::Working);
    session.diff = DiffStat {
        added: 46,
        removed: 9,
        files: 2,
    };
    desk.hears(vec![
        told(&session),
        asked_for(&session, "Refresh it"),
        edited(&session),
    ]);
    desk.pass(RESTED);
    session.agent_status = AgentStatus::ReadyForReview;
    desk.hears(vec![told(&session)]);
    session
}

fn watched(desk: &mut Desk<'_>, session: &TaskSession, frames: usize, seen: &mut Vec<String>) {
    for _ in 0..frames {
        let words = desk.row_words(session.id);
        if seen.last() != Some(&words) {
            seen.push(words);
        }
        desk.pass(1);
    }
}

#[gpui_kit::test]
fn the_word_of_a_row_changes_once_when_the_proof_comes_after_the_turn(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let session = ends_a_turn(&mut desk);
    let mut seen = Vec::new();
    watched(&mut desk, &session, A_PROOF_COMES_AFTER, &mut seen);
    desk.hears(vec![proven(&session)]);
    watched(&mut desk, &session, LONG_AFTER, &mut seen);
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert_eq!(seen[1], "Widget timeline|Tests passed", "{seen:?}");
}

#[gpui_kit::test]
fn a_proof_that_never_comes_does_not_keep_a_row_at_work(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let session = ends_a_turn(&mut desk);
    let mut seen = Vec::new();
    watched(&mut desk, &session, LONG_AFTER, &mut seen);
    assert_eq!(seen.len(), 2, "{seen:?}");
    assert_eq!(seen[1], "Widget timeline|Not checked", "{seen:?}");
}
