#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{BusEvent, TaskSession, TraceKind, TracePayload};
use ade_ui::Shell;
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::keys::{bind, press};
use support::review::{Desk, desk};
use support::settings::{click, typed};
use support::{feed, open, trace};

const TASK: &str = "Reword the notes of the harbor.";

fn asked(shell: &Entity<Shell>, desk: &Desk, cx: &mut VisualTestContext) {
    let mut session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    session.title = "Reword the notes…".to_owned();
    session.prompt = TASK.to_owned();
    session.touch();
    let mut prompt = trace(&session, TraceKind::Prompt, TASK).with_payload(TracePayload::Text {
        text: TASK.to_owned(),
    });
    prompt.started_at += TimeDelta::seconds(5);
    feed(
        shell,
        cx,
        vec![
            BusEvent::Session(Arc::new(session)),
            BusEvent::Trace(Arc::new(prompt)),
        ],
    );
}

fn subject(desk: &Desk) -> String {
    desk.repo.git(&["log", "-1", "--format=%s"])
}

#[gpui_kit::test]
fn a_commit_nobody_named_is_named_after_the_task(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Reword the notes of the harbor");
}

#[gpui_kit::test]
fn a_commit_takes_two_keys(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    bind(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    press(cx, "cmd-shift-g");
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Reword the notes of the harbor");
}

#[gpui_kit::test]
fn what_the_person_wrote_goes_with_enter(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Say it better", cx);
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert_eq!(subject(&desk), "Say it better");
}

#[gpui_kit::test]
fn without_a_task_since_the_last_commit_a_name_is_still_asked_for(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    desk.edit(cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });
}
