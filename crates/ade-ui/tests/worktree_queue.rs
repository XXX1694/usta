#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, PermissionMode, SessionId, TaskSession};
use ade_ui::Shell;
use ade_ui::cockpit::{Choices, SlotStart};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::repo::{commit_all, write};
use support::yard::{Desk, desk, quitting_agent};
use support::{feed, frame, open, wait_until};

fn worked(
    shell: &Entity<Shell>,
    desk: &Desk,
    branch: &str,
    after: Option<SessionId>,
    cx: &mut VisualTestContext,
) -> SessionId {
    let wanted = SlotStart {
        project: desk.project,
        choices: Choices::default().with_mode(PermissionMode::Default),
        branch: branch.to_owned(),
        from: None,
        setup: false,
    };
    cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.start_in_slot(wanted, window, cx))
    });
    let (id, slot) = desk.started(after, cx);
    wait_until(cx, "the agent to start", |cx| runs(desk, id, cx));
    write(&slot, "work.txt", branch);
    commit_all(&slot, "some work");
    cx.update(|window, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.open_agent_terminal(window, cx));
        window.input("q", cx);
        window.press("enter", cx);
    });
    let session = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        })
    };
    wait_until(cx, "the agent to quit", |cx| {
        session(cx).agent_status == AgentStatus::Done
    });
    let mut known = session(cx);
    known.agent_session = Some(id.to_string());
    known.touch();
    feed(shell, cx, vec![BusEvent::Session(Arc::new(known))]);
    id
}

fn runs(desk: &Desk, id: SessionId, cx: &mut VisualTestContext) -> bool {
    desk.cockpit.read_with(cx, |cockpit, cx| {
        let terminals = cockpit.terminals().read(cx);
        terminals.running_agent(id, cx).is_some()
    })
}

#[gpui_kit::test]
fn a_second_worktree_session_waits_for_its_turn_and_runs_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    quitting_agent(&shell, &desk.repo.base, cx);
    let first = worked(&shell, &desk, "usta/first", None, cx);
    let second = worked(&shell, &desk, "usta/second", Some(first), cx);

    for id in [first, second, second] {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.open_session(id, cx));
        cx.update(|window, cx| {
            let resumed = desk
                .cockpit
                .update(cx, |cockpit, cx| cockpit.resume_session(id, window, cx));
            assert!(resumed, "it is remembered");
        });
    }
    wait_until(cx, "both to run again", |cx| {
        runs(&desk, first, cx) && runs(&desk, second, cx)
    });
    frame(cx);
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.selected(), Some(second), "nobody was led away");
        assert!(!cockpit.preparing_slot());
    });
}
