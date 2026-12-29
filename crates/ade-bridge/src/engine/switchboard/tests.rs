use ade_core::{TraceKind, TracePayload};
use ade_project::Approvals;
use serde_json::json;
use tokio::sync::mpsc::unbounded_channel;

use super::*;
use crate::event::HookEvent;

const SILENCE: Duration = Duration::from_secs(6 * 60);

#[tokio::test(start_paused = true)]
async fn a_helper_that_says_nothing_is_noticed_on_the_round() {
    let bus = EventBus::new(256);
    let (own, incoming) = unbounded_channel();
    let approvals = Approvals::at(std::path::Path::new("/nowhere"));
    let checks = Checks::of(approvals, "/bin/sh", own.clone());
    let mut warnings = bus.queue(|event| match event {
        BusEvent::Trace(row) => row.kind == TraceKind::Error,
        _ => false,
    });
    let mut engine = Engine::new(
        bus.clone(),
        checks,
        News::default(),
        Recalls::default(),
        Neighbours::default(),
        incoming,
    );
    let running = tokio::spawn(async move { engine.run().await });
    let session = TaskSession::new("One", "", "/work");
    let id = session.id;
    bus.publish_session(session);
    let started = json!({
        "hook_event_name": "SubagentStart", "agent_id": "a1", "agent_type": "Explore",
    });
    let event = HookEvent::parse(started).unwrap();
    own.send(Incoming::Event {
        session: id,
        event,
        passed: None,
    })
    .unwrap();

    tokio::time::sleep(SILENCE).await;
    let Some(BusEvent::Trace(row)) = warnings.try_recv() else {
        panic!("nobody made the round");
    };
    let TracePayload::Text { text } = &row.payload else {
        panic!("without words");
    };
    assert!(text.contains("Explore has sent nothing"), "{text}");
    running.abort();
}
