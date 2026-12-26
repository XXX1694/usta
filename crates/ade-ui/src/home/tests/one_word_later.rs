use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Cost, Morning, Outcome, Proof, QueueDraft, QueueStep, QueuedTask,
    TaskSession, time,
};
use chrono::TimeDelta;
use gpui_kit::TestAppContext;
use gpui_kit::base::test_support::texts;

use super::{Desk, RESTED, desk, told};
use crate::evidence::tests::proof;
use crate::ids;

fn words_of(desk: &mut Desk<'_>, task: &QueuedTask) -> String {
    let row = ids::queue_over(task.id);
    desk.cx.update(|window, _| {
        let drawn = texts(window);
        let own = drawn.iter().filter(|text| text.path().contains(&row));
        let own: Vec<&str> = own.map(|text| text.text()).collect();
        own.join("|")
    })
}

fn proved(session: &TaskSession) -> Proof {
    let mut proof = proof("src/total.rs", true, false);
    proof.session_id = session.id;
    proof
}

fn done_in_the_queue(desk: &mut Desk<'_>) -> (TaskSession, QueuedTask) {
    let session = desk.session("Add lemonade", AgentStatus::ReadyForReview);
    let draft = QueueDraft::new(desk.project.id, "Add lemonade");
    let mut task = QueuedTask::new(draft, 0, time::now());
    (task.step, task.session_id) = (QueueStep::Done, Some(session.id));
    task.ended_at = Some(time::now());
    let morning = Morning {
        task: task.id,
        outcome: Outcome::Proven,
        reason: None,
        proof: Some(proved(&session)),
        notices: Vec::new(),
        cost: Cost::default(),
        stretches: Vec::new(),
        made_at: time::now(),
    };
    desk.hears(vec![
        told(&session),
        BusEvent::Proof(Arc::new(proved(&session))),
        BusEvent::QueueTask(Arc::new(task.clone())),
        BusEvent::QueueMorning(Arc::new(morning)),
    ]);
    desk.pass(RESTED);
    (session, task)
}

#[gpui_kit::test]
fn a_task_of_the_queue_whose_work_was_changed_since_says_the_same_word_as_the_rest(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    let (session, task) = done_in_the_queue(&mut desk);
    assert!(!words_of(&mut desk, &task).contains("Not checked"));

    let mut undone = proved(&session);
    undone.may_have_changed(undone.ended_at + TimeDelta::seconds(1));
    desk.hears(vec![BusEvent::Proof(Arc::new(undone))]);
    desk.pass(RESTED);
    let said = words_of(&mut desk, &task);
    assert!(said.contains("Not checked"), "{said}");
}
