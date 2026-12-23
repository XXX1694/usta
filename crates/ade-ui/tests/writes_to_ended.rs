#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::AgentStatus;
use ade_ui::ids;
use gpui_kit::TestAppContext;

use support::failing::{Stage, shows};
use support::frame;
use support::mac::until;

const TALKS: &str = "start; while :; do hear; prompt; answer \"Done.\"; done\n";

#[gpui_kit::test]
fn a_message_brings_an_ended_session_back(cx: &mut TestAppContext) {
    let stage = Stage::new(TALKS);
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.says("fix the total", cx);
    until(cx, "the first answer", |cx| {
        !desk.session(id, cx).prompt.is_empty()
            && desk.session(id, cx).agent_status != AgentStatus::Working
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.end_session(id, cx));
    frame(cx);
    assert!(!desk.session(id, cx).is_active());

    desk.says("now the tax", cx);
    until(cx, "the message to arrive", |_| {
        stage
            .typed()
            .iter()
            .any(|line| line.contains("now the tax"))
    });
    let runs = stage.runs();
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(runs[1].contains("--resume"), "{runs:?}");
    until(cx, "the queue to be empty", |cx| !shows(ids::QUEUE, cx));
}

#[gpui_kit::test]
fn an_empty_enter_brings_nothing_back(cx: &mut TestAppContext) {
    let stage = Stage::new(TALKS);
    let (desk, cx) = stage.opens(cx);
    let id = desk.begins(stage.folder.path(), cx);
    desk.is_ready(id, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.end_session(id, cx));
    frame(cx);
    desk.says(" ", cx);
    assert_eq!(stage.runs().len(), 1);
    assert!(!desk.session(id, cx).is_active());
}
