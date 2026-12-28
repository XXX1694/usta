use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession, time};
use ade_ui::Shell;
use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::repo::write;
use crate::support::settings::click;
use crate::support::yard::{Desk, desk};
use crate::support::{feed, frame, open, wait_until};

fn allows_one(desk: &Desk, shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    view.update(cx, |view, cx| view.set_slot_limit(desk.project, 1, cx));
    wait_until(cx, "the limit to be saved", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .setup(desk.project)
                .is_some_and(|setup| setup.config.worktrees.slots == 1)
        })
    });
}

fn known(desk: &Desk, id: SessionId, cx: &mut VisualTestContext) -> TaskSession {
    desk.cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    })
}

fn only_answered(
    desk: &Desk,
    shell: &Entity<Shell>,
    (id, title): (SessionId, &str),
    cx: &mut VisualTestContext,
) {
    let mut answered = known(desk, id, cx);
    answered.rename(title);
    answered.agent_status = AgentStatus::Idle;
    answered.turn_started_at = Some(time::now());
    answered.touch();
    feed(shell, cx, vec![BusEvent::Session(Arc::new(answered))]);
}

fn told(desk: &Desk, cx: &mut VisualTestContext) -> Option<(String, Option<&'static str>)> {
    desk.cockpit.read_with(cx, |cockpit, _| {
        let fault = cockpit.slot_fault(desk.project)?;
        Some((fault.advice(), fault.answer()))
    })
}

struct Refused {
    desk: Desk,
    tea: SessionId,
    matcha: SessionId,
    held_by_tea: PathBuf,
    held_by_matcha: PathBuf,
}

const OLD_ADVICE: &str =
    "Merge or end one of their sessions, or allow more of them in the project.";

fn refused(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Refused {
    refused_after(shell, cx, |_, _| {})
}

fn refused_after(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    with_tea_in_front: impl FnOnce(&Desk, &mut VisualTestContext),
) -> Refused {
    let desk = desk(shell, cx);
    allows_one(&desk, shell, cx);
    assert!(desk.start("usta/tea", cx));
    let (tea, held_by_tea) = desk.started(None, cx);
    only_answered(&desk, shell, (tea, "Raise the tea to 750"), cx);
    with_tea_in_front(&desk, cx);
    assert!(desk.start("usta/matcha", cx));
    let (matcha, held_by_matcha) = desk.started(Some(tea), cx);
    assert_ne!(
        held_by_matcha, held_by_tea,
        "who only answered fills no place"
    );
    write(&held_by_matcha, "src/app.txt", "matcha 1500\n");
    assert!(desk.start("usta/croissant", cx));
    wait_until(cx, "the full pool to be explained", |cx| {
        told(&desk, cx).is_some()
    });
    Refused {
        desk,
        tea,
        matcha,
        held_by_tea,
        held_by_matcha,
    }
}

fn presses_free(desk: &Desk, shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    view.update(cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
    frame(cx);
    click(ids::fault_main(ids::WORKTREE), cx);
}

#[gpui_kit::test]
fn a_full_pool_names_who_only_answered_and_one_press_frees_that_copy(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let Refused {
        desk,
        tea,
        matcha,
        held_by_tea,
        held_by_matcha,
    } = refused(&shell, cx);
    let (advice, answer) = told(&desk, cx).unwrap();
    assert_eq!(
        advice,
        "“Raise the tea to 750” only answered. Free its worktree, the conversation stays."
    );
    assert_eq!(answer, Some("Free"));

    presses_free(&desk, &shell, cx);
    wait_until(cx, "the reason to go with the press", |cx| {
        told(&desk, cx).is_none()
    });
    assert_eq!(known(&desk, tea, cx).agent_status, AgentStatus::Done);
    assert_eq!(known(&desk, matcha, cx).agent_status, AgentStatus::Idle);

    assert!(desk.start("usta/croissant", cx));
    let (_, given) = desk.started(Some(matcha), cx);
    assert_eq!(
        given, held_by_tea,
        "the freed copy is the one that is given"
    );
    assert!(held_by_matcha.join("src/app.txt").exists());
}

#[gpui_kit::test]
fn a_session_that_went_back_to_work_is_not_ended_by_the_press(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let Refused { desk, tea, .. } = refused(&shell, cx);
    let mut works = known(&desk, tea, cx);
    works.agent_status = AgentStatus::Working;
    works.touch();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(works))]);

    presses_free(&desk, &shell, cx);
    waits_for_the_old_advice(&desk, cx);
    assert_eq!(known(&desk, tea, cx).agent_status, AgentStatus::Working);
}

fn waits_for_the_old_advice(desk: &Desk, cx: &mut VisualTestContext) {
    wait_until(cx, "the refusal to say what is true now", |cx| {
        told(desk, cx).is_some_and(|(advice, _)| advice == OLD_ADVICE)
    });
}

#[gpui_kit::test]
fn a_copy_that_got_a_file_after_the_refusal_is_not_taken_from_its_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let Refused {
        desk,
        tea,
        held_by_tea,
        ..
    } = refused(&shell, cx);
    assert_eq!(told(&desk, cx).unwrap().1, Some("Free"));
    write(&held_by_tea, "notes.txt", "tea 750\n");

    presses_free(&desk, &shell, cx);
    waits_for_the_old_advice(&desk, cx);
    assert_eq!(known(&desk, tea, cx).agent_status, AgentStatus::Idle);
    assert!(held_by_tea.join("notes.txt").exists());
    assert_eq!(told(&desk, cx).unwrap().1, Some("Open the project"));
}

#[gpui_kit::test]
fn a_session_with_a_second_terminal_is_not_offered_to_be_freed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let Refused { desk, tea, .. } = refused_after(&shell, cx, |desk, cx| {
        cx.update(|window, cx| {
            desk.cockpit
                .update(cx, |cockpit, cx| cockpit.new_terminal(window, cx));
        });
        frame(cx);
    });
    let runs = desk
        .cockpit
        .read_with(cx, |cockpit, cx| cockpit.ending(tea, cx).terminals);
    assert!(runs > 1, "a second terminal runs in it: {runs}");
    let (advice, answer) = told(&desk, cx).unwrap();
    assert_eq!(advice, OLD_ADVICE, "ending it would ask first");
    assert_eq!(answer, Some("Open the project"));
}
