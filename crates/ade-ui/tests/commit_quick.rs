#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, TaskSession, TraceKind, TracePayload};
use ade_ui::Shell;
use ade_ui::ids;
use chrono::TimeDelta;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::keys::{bind, press};
use support::review::{Desk, FILE, desk};
use support::settings::{click, typed};
use support::{feed, frame, open, trace};

const TASK: &str = "Reword the notes of the harbor.";

fn asked(shell: &Entity<Shell>, desk: &Desk, cx: &mut VisualTestContext) {
    asked_for(shell, desk, TASK, cx);
}

fn asked_for(shell: &Entity<Shell>, desk: &Desk, task: &str, cx: &mut VisualTestContext) {
    let mut session = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(desk.session).unwrap())
    });
    session.title = "Reword the notes…".to_owned();
    session.prompt = task.to_owned();
    session.touch();
    let mut prompt = trace(&session, TraceKind::Prompt, task).with_payload(TracePayload::Text {
        text: task.to_owned(),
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
fn a_key_in_the_task_never_names_a_commit(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let task = "Use sk-ant-api03-AbCdEf1234567890 as the key of the shop";
    asked_for(&shell, &desk, task, cx);
    desk.edit(cx);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn a_name_the_person_gave_a_session_is_not_for_everybody(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    asked(&shell, &desk, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        assert!(cockpit.rename_session(desk.session, "Do NOT show Peter", cx));
    });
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

#[gpui_kit::test]
fn what_git_says_goes_by_itself_but_never_with_an_undo(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let passes = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(11));
        frame(cx);
    };
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Say it better", cx);
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    assert!(
        desk.said(cx).starts_with("Committed as"),
        "{}",
        desk.said(cx)
    );
    passes(cx);
    assert_eq!(desk.said(cx), "");

    let longer = format!("{}one more\n", desk.repo.read(FILE));
    let view = desk.write(cx, FILE, &longer, 1);
    click(ids::hunk_revert(FILE, view.files[0].hunks[0].old_start), cx);
    desk.wait_for(cx, "the hunk to be taken back", |view| {
        view.files.is_empty()
    });
    assert_eq!(desk.said(cx), "Change discarded");
    passes(cx);
    assert_eq!(
        desk.said(cx),
        "Change discarded",
        "its Undo is still wanted"
    );
}
