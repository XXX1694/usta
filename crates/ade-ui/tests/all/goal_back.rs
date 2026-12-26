use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, CheckpointNews, EventBus, TaskSession, TraceKind, TracePayload,
};
use ade_git::Checkpoints;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::agent::{ready, status, write};
use crate::support::repo::Repo;
use crate::support::{feed, frame, open_on, trace, use_fake_agent, wait_until};

const GOAL: &str = "/goal every coupon has a test";

#[gpui_kit::test]
fn the_goal_leads_back_to_the_files_before_it(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let bus = EventBus::new(256);
    let mut wanted = bus.queue(|event| matches!(event, BusEvent::GoBack(_)));
    let (shell, cx) = open_on(cx, &bus);
    let repo = Repo::new();
    repo.write("cart.rs", "one\n");
    repo.commit_all("shop");
    let tools = tempfile::tempdir().unwrap();
    use_fake_agent(&shell, tools.path(), cx);
    let (cockpit, id) = ready(&shell, &repo.root, cx);
    let point = Checkpoints::of(&repo.root, &id.to_string())
        .unwrap()
        .take(GOAL)
        .unwrap();
    write(cx, GOAL, "enter");
    let session = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    let message = trace(&session, TraceKind::Prompt, GOAL)
        .with_payload(TracePayload::Text {
            text: GOAL.to_owned(),
        })
        .finished();
    let taken = Arc::new(CheckpointNews::Taken(point.clone()));
    let told = vec![
        BusEvent::Trace(Arc::new(message)),
        BusEvent::Checkpoint(id, taken),
    ];
    feed(&shell, cx, told);
    status(&shell, id, AgentStatus::Idle, cx);
    repo.write("cart.rs", "one\nand a coupon\n");
    let sees = |id: &'static str, cx: &mut gpui_kit::VisualTestContext| {
        cx.update(|window, _| window.try_find(id).is_some())
    };
    assert!(sees(ids::GOAL_CARD, cx));
    wait_until(cx, "the point to be read", |cx| {
        frame(cx);
        sees(ids::GOAL_BACK, cx)
    });
    cx.update(|window, cx| window.click(ids::GOAL_BACK, cx));
    wait_until(cx, "the files to be compared", |cx| sees(ids::BACK_YES, cx));
    cx.update(|window, cx| window.click(ids::BACK_YES, cx));
    let mut asked = None;
    wait_until(cx, "the return to be asked for", |_| {
        if let Some(BusEvent::GoBack(wanted)) = wanted.try_recv() {
            asked = Some(wanted.checkpoint.clone());
        }
        asked.is_some()
    });
    assert_eq!(asked, Some(point.id));
}
