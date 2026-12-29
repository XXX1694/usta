use std::time::Duration;

use ade_core::{BusEvent, BusQueue, SessionId, TraceKind};
use ade_project::Approvals;
use serde_json::json;
use tokio::sync::mpsc::unbounded_channel;

use super::*;
use crate::event::HookEvent;

const SOON: Duration = Duration::from_secs(5);

fn desk(bus: &EventBus) -> Arc<Desk> {
    let (own, _) = unbounded_channel();
    Arc::new(Desk {
        bus: bus.clone(),
        checks: Checks::of(
            Approvals::at(std::path::Path::new("/nowhere")),
            "/bin/sh",
            own,
        ),
        news: News::default(),
        neighbours: Neighbours::default(),
        recalls: Recalls::default(),
    })
}

fn hook(session: SessionId, name: &str, mut body: serde_json::Value) -> Errand {
    body["hook_event_name"] = name.into();
    let event = HookEvent::parse(body).unwrap();
    Errand::Hook(Box::new(Incoming::Event {
        session,
        event,
        passed: None,
    }))
}

fn says(session: SessionId, number: usize) -> Errand {
    let words = json!({
        "message_id": format!("m{number}"), "index": 0, "final": true,
        "delta": format!("word {number}"),
    });
    hook(session, "MessageDisplay", words)
}

fn messages(bus: &EventBus) -> BusQueue {
    bus.queue(|event| matches!(event, BusEvent::Trace(row) if row.kind == TraceKind::Message))
}

async fn next_words(heard: &mut BusQueue) -> String {
    match tokio::time::timeout(SOON, heard.recv()).await.unwrap() {
        Some(BusEvent::Trace(row)) => row.summary.clone(),
        other => panic!("{other:?}"),
    }
}

async fn until(what: &str, is_so: impl Fn() -> bool) {
    let waited = tokio::time::timeout(SOON, async {
        while !is_so() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    });
    assert!(waited.await.is_ok(), "{what}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_ended_has_no_queue_and_a_late_word_still_comes_in_order() {
    let bus = EventBus::new(64);
    let (desk, mut heard) = (desk(&bus), messages(&bus));
    let session = TaskSession::new("One", "", "/work");
    let mut room = Room::of(&session, &desk.neighbours);
    assert!(!room.has_a_queue(), "nothing to do, no queue");

    room.give(says(session.id, 0), &desk);
    assert_eq!(next_words(&mut heard).await, "word 0");
    assert!(room.has_a_queue(), "a living session keeps its queue");

    let mut ended = session.clone();
    ended.agent_status = AgentStatus::Done;
    ended.touch();
    room.give(Errand::Window(Arc::new(ended)), &desk);
    until("the queue to go", || !room.has_a_queue()).await;

    for number in 1..200 {
        room.give(says(session.id, number), &desk);
    }
    for number in 1..200 {
        assert_eq!(next_words(&mut heard).await, format!("word {number}"));
    }
    until("the queue to go again", || !room.has_a_queue()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_prompt_that_waits_in_the_queue_already_counts_as_work() {
    let bus = EventBus::new(64);
    let desk = desk(&bus);
    let session = TaskSession::new("One", "", "/work");
    let mut room = Room::of(&session, &desk.neighbours);
    let busy = Arc::clone(&room.live);
    let held = busy.lock().await;

    room.give(
        hook(session.id, "UserPromptSubmit", json!({ "prompt": "Go" })),
        &desk,
    );
    let beside = || desk.neighbours.at_work_beside(SessionId::new());
    assert_eq!(beside(), std::slice::from_ref(&session.project_root));
    drop(held);
    room.give(
        hook(
            session.id,
            "Stop",
            json!({ "last_assistant_message": "ok" }),
        ),
        &desk,
    );
    until("the turn to end", || beside().is_empty()).await;
}
