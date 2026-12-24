#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::agent::{write, written};
use support::{feed, frame, open, open_session, project, session};

struct Two {
    first: SessionId,
    second: SessionId,
    removed: ade_core::ProjectId,
}

fn two(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Two {
    let harbor = project("harbor_app");
    let ledger = project("ledger_web");
    let first: TaskSession = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let second = session(&ledger, "Export to CSV", AgentStatus::Idle);
    let two = Two {
        first: first.id,
        second: second.id,
        removed: harbor.id,
    };
    feed(
        shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Project(Arc::new(ledger)),
            BusEvent::Session(Arc::new(first)),
            BusEvent::Session(Arc::new(second)),
        ],
    );
    two
}

fn placeholder_is_for_a_goal(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> bool {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).goal_mode())
}

#[gpui_kit::test]
fn each_chat_keeps_its_own_draft_with_the_cursor_at_the_end(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let two = two(&shell, cx);
    open_session(&shell, cx, two.first);
    write(cx, "rotate the key", "");

    open_session(&shell, cx, two.second);
    assert_eq!(written(&shell, cx), "");
    write(cx, "add a column", "");

    open_session(&shell, cx, two.first);
    assert_eq!(written(&shell, cx), "rotate the key");
    cx.update(|window, cx| window.input(" today", cx));
    frame(cx);
    assert_eq!(written(&shell, cx), "rotate the key today");

    cx.update(|window, cx| window.press("cmd-z", cx));
    frame(cx);
    assert_ne!(written(&shell, cx), "add a column");

    open_session(&shell, cx, two.second);
    assert_eq!(written(&shell, cx), "add a column");
}

#[gpui_kit::test]
fn a_goal_being_written_comes_back_as_a_goal(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let two = two(&shell, cx);
    open_session(&shell, cx, two.first);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.toggle_goal_mode(window, cx));
    });
    frame(cx);
    write(cx, "the tests pass", "");

    open_session(&shell, cx, two.second);
    assert!(!placeholder_is_for_a_goal(&shell, cx));
    assert_eq!(written(&shell, cx), "");
    cx.update(|window, _| assert!(window.try_find(ids::COMPOSER_GOAL_CANCEL).is_none()));

    open_session(&shell, cx, two.first);
    assert!(placeholder_is_for_a_goal(&shell, cx));
    assert_eq!(written(&shell, cx), "the tests pass");
    cx.update(|window, _| assert!(window.try_find(ids::COMPOSER_GOAL_CANCEL).is_some()));
}

#[gpui_kit::test]
fn a_removed_session_takes_its_draft_with_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let two = two(&shell, cx);
    open_session(&shell, cx, two.first);
    write(cx, "rotate the key", "");
    open_session(&shell, cx, two.second);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    assert_eq!(
        view.read_with(cx, |view, cx| view.draft_of(two.first, cx)),
        Some("rotate the key".to_owned())
    );

    feed(&shell, cx, vec![BusEvent::ProjectRemoved(two.removed)]);

    assert_eq!(
        view.read_with(cx, |view, cx| view.draft_of(two.first, cx)),
        None
    );
}

#[gpui_kit::test]
fn a_file_picked_for_one_chat_does_not_land_in_another(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let two = two(&shell, cx);
    open_session(&shell, cx, two.first);
    write(cx, "look at", "");
    open_session(&shell, cx, two.second);
    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    let file = PathBuf::from("/work/harbor_app/lib/main.dart");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.put_files(two.first, std::slice::from_ref(&file), window, cx);
        });
    });
    frame(cx);
    let attached = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            (view.attached(two.first), view.attached(two.second))
        })
    };
    assert_eq!(attached(cx), (vec![file.clone()], Vec::new()));
    assert_eq!(written(&shell, cx), "");
    cx.update(|window, _| assert!(window.try_find(ids::SHELF).is_none()));

    open_session(&shell, cx, two.first);
    assert_eq!(written(&shell, cx), "look at");
    assert_eq!(attached(cx).0, [file]);
    cx.update(|window, _| assert!(window.try_find(ids::SHELF).is_some()));
}

#[gpui_kit::test]
fn the_thinking_clock_counts_from_when_the_work_started(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let first = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let second = session(&harbor, "Export to CSV", AgentStatus::Working);
    let (first_id, second_id) = (first.id, second.id);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(first)),
            BusEvent::Session(Arc::new(second)),
        ],
    );
    cx.executor().advance_clock(Duration::from_secs(30));
    open_session(&shell, cx, first_id);
    cx.executor().advance_clock(Duration::from_secs(30));
    open_session(&shell, cx, second_id);
    open_session(&shell, cx, first_id);

    let view = shell.read_with(cx, |shell, _| shell.session().clone());
    for id in [first_id, second_id] {
        let worked = view.read_with(cx, |view, cx| view.worked_for(id, cx));
        assert!(
            worked >= Some(Duration::from_secs(60)),
            "{id} has worked {worked:?}"
        );
    }
}
