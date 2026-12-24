#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentKind, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::{CenterView, Choices, PanelTab};
use ade_ui::new_session::{NewSessionForm, Place};
use ade_ui::{ids, toasts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, Focusable as _, ParentElement as _};
use gpui_kit::{TestAppContext, VisualTestContext};

use support::settings::click;
use support::wakeups::{UNTIL_IT_STANDS, pass};
use support::yard::{Desk, desk, quitting_agent};
use support::{feed, frame, open, open_session, wait_until};

fn in_the_folder(desk: &Desk, cx: &mut VisualTestContext) -> SessionId {
    let session = cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            cockpit
                .start_session(
                    desk.project,
                    Choices::default().of(AgentKind::Shell),
                    window,
                    cx,
                )
                .unwrap()
        })
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    frame(cx);
    session
}

fn newcomer(desk: &Desk, known: &[SessionId], cx: &mut VisualTestContext) -> SessionId {
    let find = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .state()
                .sessions()
                .iter()
                .map(|session| session.id)
                .find(|id| !known.contains(id))
        })
    };
    wait_until(cx, "the worktree session to exist", |cx| find(cx).is_some());
    find(cx).unwrap()
}

fn shown(desk: &Desk, cx: &mut VisualTestContext) -> (CenterView, Option<SessionId>, PanelTab) {
    desk.cockpit.read_with(cx, |cockpit, _| {
        (cockpit.view(), cockpit.selected(), cockpit.panel_tab())
    })
}

fn said(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        toasts::shown(cx)
            .iter()
            .map(|toast| toast.message().to_string())
            .collect()
    })
}

fn told(cx: &mut VisualTestContext) -> Vec<(String, String)> {
    cx.update(|_, cx| {
        toasts::shown(cx)
            .iter()
            .map(|toast| {
                let headline = toast.heading().map(ToString::to_string);
                (headline.unwrap_or_default(), toast.message().to_string())
            })
            .collect()
    })
}

fn in_its_terminal(desk: &Desk, session: SessionId, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let terminals = desk.cockpit.read(cx).terminals().read(cx);
        terminals
            .active(session)
            .is_some_and(|tab| tab.view.focus_handle(cx).is_focused(window))
    })
}

#[gpui_kit::test]
fn a_ready_worktree_does_not_pull_the_person_out_of_another_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let first = in_the_folder(&desk, cx);
    let second = in_the_folder(&desk, cx);
    assert!(desk.start("usta/later", cx));
    cx.update(|_, cx| {
        desk.cockpit
            .update(cx, |cockpit, cx| cockpit.open_session(first, cx));
    });

    let arrived = newcomer(&desk, &[first, second], cx);
    frame(cx);

    assert_eq!(
        shown(&desk, cx),
        (CenterView::Session, Some(first), PanelTab::Changes)
    );
    assert!(!in_its_terminal(&desk, arrived, cx));
    assert_eq!(said(cx), ["Started in its worktree"]);

    pass(UNTIL_IT_STANDS, cx);
    let note = cx.update(|window, _| {
        (0..9)
            .find(|id| window.try_find(ids::toast(*id)).is_some())
            .unwrap()
    });
    click(ids::toast(note), cx);
    assert_eq!(shown(&desk, cx).1, Some(arrived));
    assert!(said(cx).is_empty());
}

#[gpui_kit::test]
fn a_ready_worktree_does_not_take_the_keyboard_from_a_text(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let first = in_the_folder(&desk, cx);
    assert!(desk.start("usta/later", cx));
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("half a", cx);
    });

    let arrived = newcomer(&desk, &[first], cx);
    frame(cx);
    cx.update(|window, cx| window.input(" word", cx));
    frame(cx);

    assert_eq!(shown(&desk, cx).1, Some(first));
    assert!(!in_its_terminal(&desk, arrived, cx));
    let written = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(written, "half a word");
}

#[gpui_kit::test]
fn the_terminal_has_the_keyboard_after_the_dialog_that_started_it_closes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let first = in_the_folder(&desk, cx);
    click(ids::COMPOSER, cx);
    let form = cx.update(|window, cx| {
        let cockpit = desk.cockpit.clone();
        let form = cx.new(|cx| NewSessionForm::new(cockpit, Some(desk.project), window, cx));
        let shown = form.clone();
        window.open_dialog(cx, move |dialog, _, _| dialog.child(shown.clone()));
        form
    });
    wait_until(cx, "the project to be known as a repository", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .worktrees(desk.project)
                .is_some_and(|known| known.repository)
        })
    });
    cx.update(|window, cx| {
        form.update(cx, |form, cx| {
            form.choose(|choices| choices.agent = AgentKind::Shell, cx);
            form.set_place(Place::Worktree, cx);
            form.set_branch("usta/dialog", window, cx);
        });
    });
    frame(cx);
    click(ids::NEW_SESSION_START, cx);

    let arrived = newcomer(&desk, &[first], cx);
    frame(cx);

    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
    assert_eq!(
        shown(&desk, cx),
        (CenterView::Session, Some(arrived), PanelTab::Terminal)
    );
    assert!(in_its_terminal(&desk, arrived, cx));
    assert!(said(cx).is_empty());
}

#[gpui_kit::test]
fn a_worktree_that_cannot_be_made_is_told_when_no_dialog_is_open(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert!(desk.start("not a branch", cx));
    wait_until(cx, "the refusal", |cx| desk.problem(cx).is_some());

    assert_eq!(
        told(cx),
        [(
            "This name does not fit a branch".to_owned(),
            "“not a branch” has signs git does not take. Letters, numbers, - and / do.".to_owned()
        )]
    );
}

#[gpui_kit::test]
fn a_conversation_resumed_in_its_worktree_waits_behind_the_open_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let first = in_the_folder(&desk, cx);
    quitting_agent(&shell, &desk.repo.base, cx);
    assert!(desk.start("usta/again", cx));
    let (ended, slot) = desk.started(Some(first), cx);
    desk.finish(ended, cx);
    let mut known = desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(ended).unwrap())
    });
    known.agent = AgentKind::Claude;
    known.agent_session = Some("6020c294-1a2b-4c3d-8e9f-001122334455".to_owned());
    known.touch();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(known))]);
    let resume = |cx: &mut VisualTestContext| {
        let resumed = cx.update(|window, cx| {
            desk.cockpit.update(cx, |cockpit, cx| {
                let resumed = cockpit.resume_session(ended, window, cx);
                cockpit.open_session(first, cx);
                cockpit.show_panel(PanelTab::Changes, cx);
                resumed
            })
        });
        assert!(resumed);
    };

    resume(cx);
    wait_until(cx, "the conversation to run", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().session(ended).unwrap().is_active()
        })
    });
    frame(cx);
    assert_eq!(
        shown(&desk, cx),
        (CenterView::Session, Some(first), PanelTab::Changes)
    );
    assert_eq!(said(cx), ["Started in its worktree"]);

    open_session(&shell, cx, ended);
    desk.finish(ended, cx);
    std::fs::remove_dir_all(&slot).unwrap();
    resume(cx);
    wait_until(cx, "the refusal", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .state()
                .session(ended)
                .unwrap()
                .activity
                .as_deref()
                .is_some_and(|said| said.starts_with("Not resumed"))
        })
    });
    assert_eq!(
        told(cx).first(),
        Some(&(
            "The worktree of this session was removed".to_owned(),
            "Its commits are still on its branch. Start a new session to go on.".to_owned()
        ))
    );
    assert_eq!(shown(&desk, cx).1, Some(first));
}
