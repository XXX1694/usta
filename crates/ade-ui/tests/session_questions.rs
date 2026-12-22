#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentStatus, SessionId};
use ade_ui::ids;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};
use support::kept::{ACT, DELETE, RENAME, choose, click, kept, open, press};
use support::{cockpit, frame, session};

fn has_focus(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| {
        window
            .try_find(id)
            .is_some_and(|found| found.focused() == Some(true))
    })
}

fn tab_to_cancel(cx: &mut VisualTestContext) {
    for _ in 0..6 {
        if has_focus(cx, ids::QUESTION_CANCEL) || has_focus(cx, "cancel") {
            return;
        }
        press(cx, "tab");
    }
    panic!("Tab never reached Cancel");
}

fn asks(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, cx| window.has_active_dialog(cx))
}

#[gpui_kit::test]
fn enter_on_cancel_keeps_the_session(cx: &mut TestAppContext) {
    let kept = kept(1);
    let (_, cx) = open(cx, &kept, &[]);
    let id = kept.ended[0].id;
    click(cx, ids::earlier(kept.project.id, false));

    choose(cx, id, DELETE);
    tab_to_cancel(cx);
    press(cx, "enter");

    assert!(!asks(cx));
    assert!(kept.store.session(id).unwrap().is_some());
}

fn status(
    shell: &gpui_kit::Entity<ade_ui::Shell>,
    id: SessionId,
    cx: &mut VisualTestContext,
) -> AgentStatus {
    cockpit(shell, cx).read_with(cx, |view, _| view.state().session(id).unwrap().agent_status)
}

#[gpui_kit::test]
fn enter_on_cancel_does_not_end_a_working_session(cx: &mut TestAppContext) {
    let kept = kept(0);
    let running = session(&kept.project, "Still going", AgentStatus::Working);
    let (shell, cx) = open(cx, &kept, &[&running]);

    choose(cx, running.id, ACT);
    tab_to_cancel(cx);
    press(cx, "enter");

    assert!(!asks(cx));
    assert_eq!(status(&shell, running.id, cx), AgentStatus::Working);
}

#[gpui_kit::test]
fn enter_on_cancel_keeps_the_name(cx: &mut TestAppContext) {
    let kept = kept(0);
    let running = session(&kept.project, "First prompt", AgentStatus::Working);
    let (shell, cx) = open(cx, &kept, &[&running]);

    choose(cx, running.id, RENAME);
    cx.update(|window, cx| window.input("Ledger export", cx));
    tab_to_cancel(cx);
    press(cx, "enter");

    assert!(!asks(cx));
    cockpit(&shell, cx).read_with(cx, |view, _| {
        assert_eq!(
            view.state().session(running.id).unwrap().title,
            "First prompt"
        );
    });
}

#[gpui_kit::test]
fn a_question_about_a_session_opens_on_its_answer(cx: &mut TestAppContext) {
    let kept = kept(1);
    let running = session(&kept.project, "Still going", AgentStatus::Working);
    let (_, cx) = open(cx, &kept, &[&running]);
    let id = kept.ended[0].id;
    click(cx, ids::earlier(kept.project.id, false));

    for (row, item) in [(id, DELETE), (running.id, ACT)] {
        choose(cx, row, item);
        assert!(has_focus(cx, ids::QUESTION_ANSWER));
        press(cx, "escape");
    }
}

#[gpui_kit::test]
fn a_new_name_is_taken_by_its_button_too(cx: &mut TestAppContext) {
    let kept = kept(0);
    let running = session(&kept.project, "First prompt", AgentStatus::Working);
    let (shell, cx) = open(cx, &kept, &[&running]);

    choose(cx, running.id, RENAME);
    cx.update(|window, cx| window.input("Ledger export", cx));
    click(cx, ids::QUESTION_ANSWER.into());

    assert!(!asks(cx));
    cockpit(&shell, cx).read_with(cx, |view, _| {
        assert_eq!(
            view.state().session(running.id).unwrap().title,
            "Ledger export"
        );
    });
}
