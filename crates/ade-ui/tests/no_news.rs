#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, TaskSession, TraceKind, TracePayload, time};
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::{TestAppContext, VisualTestContext};

use support::agent::ready;
use support::failing::{headline, offers, shows};
use support::{feed, frame, open, trace, use_fake_agent};

#[gpui_kit::test]
fn a_turn_without_news_says_so_unless_a_step_runs(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let (cockpit, id) = ready(&shell, folder.path(), cx);
    let mut session = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    session.agent_status = AgentStatus::Working;
    session.touch();
    let heard = time::now();
    session.heard_at = Some(heard);
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(session.clone()))],
    );
    let looked_at = |minutes: i64, cx: &mut VisualTestContext| {
        time::hold(heard + TimeDelta::minutes(minutes));
        cockpit.update(cx, |_, cx| cx.notify());
        frame(cx);
    };
    looked_at(2, cx);
    assert!(!shows(ids::SESSION_NOTICE, cx));

    looked_at(4, cx);
    assert_eq!(headline(cx), "No news from Claude Code");
    assert_eq!(offers(cx), "Show terminal");
    assert!(shows(ids::SESSION_THINKING, cx), "it may still be at work");

    let step = trace(&session, TraceKind::Command, "Running cargo test").with_payload(
        TracePayload::Command {
            command: "cargo test".to_owned(),
            exit_code: None,
            output: String::new(),
        },
    );
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(step))]);
    looked_at(9, cx);
    assert!(!shows(ids::SESSION_NOTICE, cx), "a long step is no riddle");
}
