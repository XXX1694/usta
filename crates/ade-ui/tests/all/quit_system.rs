use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Guest, Project, SessionId, TaskSession};
use ade_ui::cockpit::Choices;
use ade_ui::ids;
use ade_ui::quit::{self, PATIENCE, Why};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::yard::desk;
use crate::support::{
    cockpit, feed, frame, open, project, quitting_warns, session, use_fake_agent, wait_until,
};

pub type Answer = Rc<Cell<Option<bool>>>;

pub fn asked(shell: &Entity<ade_ui::Shell>, why: Why, cx: &mut VisualTestContext) -> Answer {
    let cockpit = cockpit(shell, cx);
    let answer = Answer::default();
    let kept = Rc::clone(&answer);
    cx.update(|window, cx| {
        let goes = quit::may_go(&cockpit, why, window, cx);
        cx.spawn(async move |_| kept.set(Some(goes.await))).detach();
    });
    cx.run_until_parked();
    frame(cx);
    answer
}

pub fn asks(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, cx| window.has_active_dialog(cx))
}

pub fn told(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(ids::QUESTION_ANSWER).is_some())
}

pub const SYSTEM: [Why; 3] = [Why::LogOut, Why::Restart, Why::ShutDown];

#[gpui_kit::test]
fn nobody_works_so_the_mac_goes_on_without_a_question(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    for why in [Why::Asked, Why::LogOut, Why::Restart, Why::ShutDown] {
        let answer = asked(&shell, why, cx);
        assert_eq!(answer.get(), Some(true), "{why:?}");
        assert!(!asks(cx), "{why:?}");
    }
}

#[gpui_kit::test]
fn a_running_terminal_makes_the_mac_wait_for_the_answer(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert!(desk.start("usta/one", cx));
    desk.started(None, cx);
    for why in SYSTEM {
        let answer = asked(&shell, why, cx);
        assert!(told(cx), "{why:?}");
        assert_eq!(answer.get(), None, "the Mac waits");
        cx.update(|window, cx| window.click(ids::QUESTION_CANCEL, cx));
        wait_until(cx, "the Mac to hear a no", |_| answer.get().is_some());
        assert_eq!(answer.get(), Some(false), "{why:?}");
        assert!(!asks(cx));

        let answer = asked(&shell, why, cx);
        cx.update(|window, cx| window.press("escape", cx));
        wait_until(cx, "the Mac to hear another no", |_| answer.get().is_some());
        assert_eq!(answer.get(), Some(false), "{why:?}");

        let answer = asked(&shell, why, cx);
        cx.update(|window, cx| window.press("enter", cx));
        wait_until(cx, "Enter to stop nobody", |_| answer.get().is_some());
        assert_eq!(answer.get(), Some(false), "{why:?}: it came while he typed");

        let answer = asked(&shell, why, cx);
        cx.update(|window, cx| window.click(ids::QUESTION_ANSWER, cx));
        wait_until(cx, "the Mac to hear a yes", |_| answer.get().is_some());
        assert_eq!(answer.get(), Some(true), "{why:?}");
    }
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert!(
            cockpit
                .state()
                .sessions()
                .iter()
                .all(|session| session.agent_status != AgentStatus::Done),
            "an answer alone ends nobody"
        );
    });
}

#[gpui_kit::test]
fn a_question_nobody_answers_lets_the_agents_go_on(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert!(desk.start("usta/one", cx));
    desk.started(None, cx);
    let answer = asked(&shell, Why::LogOut, cx);
    assert!(told(cx));
    cx.executor().advance_clock(PATIENCE / 2);
    frame(cx);
    assert_eq!(answer.get(), None);
    cx.executor().advance_clock(PATIENCE / 2);
    wait_until(cx, "the Mac to hear a no", |_| answer.get().is_some());
    assert_eq!(answer.get(), Some(false));
    wait_until(cx, "the question to go", |cx| !asks(cx));
}

#[gpui_kit::test]
fn the_dock_asks_what_the_keys_ask_and_the_mac_does_not_wait_for_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    assert!(desk.start("usta/one", cx));
    desk.started(None, cx);
    let answer = asked(&shell, Why::Asked, cx);
    assert_eq!(
        answer.get(),
        Some(false),
        "Usta quits by itself after a yes"
    );
    assert!(told(cx));
    let again = asked(&shell, Why::Asked, cx);
    assert_eq!(again.get(), Some(false));
    cx.update(|window, cx| window.click(ids::QUESTION_CANCEL, cx));
    wait_until(cx, "one question, not two", |cx| !asks(cx));

    asked(&shell, Why::Asked, cx);
    let answer = asked(&shell, Why::Restart, cx);
    assert!(told(cx));
    assert_eq!(answer.get(), None);
    cx.update(|window, cx| window.press("escape", cx));
    wait_until(cx, "the question of the Mac to take the place", |cx| {
        !asks(cx) && answer.get() == Some(false)
    });
}

fn holds_the_mac_up_only_at_work(
    shell: &Entity<ade_ui::Shell>,
    id: SessionId,
    cx: &mut VisualTestContext,
) {
    let cockpit = cockpit(shell, cx);
    for (status, commands, holds) in [
        (AgentStatus::Idle, 0, false),
        (AgentStatus::Idle, 1, true),
        (AgentStatus::ReadyForReview, 0, false),
        (AgentStatus::Working, 0, true),
        (AgentStatus::NeedsYou, 0, true),
    ] {
        let mut known = cockpit.read_with(cx, |cockpit, _| {
            TaskSession::clone(cockpit.state().session(id).unwrap())
        });
        known.agent_status = status;
        known.commands_left_running = commands;
        feed(shell, cx, vec![BusEvent::Session(Arc::new(known))]);
        let answer = asked(shell, Why::LogOut, cx);
        assert_eq!(told(cx), holds, "{status:?}");
        if holds {
            cx.update(|window, cx| window.press("escape", cx));
            wait_until(cx, "a no", |_| answer.get() == Some(false));
            wait_until(cx, "the question to go", |cx| !asks(cx));
        } else {
            assert_eq!(answer.get(), Some(true), "{status:?}");
        }
    }
}

#[gpui_kit::test]
fn an_agent_without_a_terminal_holds_the_mac_up_like_any_other(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let guest = session(&harbor, "Round the total", AgentStatus::Idle)
        .with_guest(Guest::named("gemini", "Gemini CLI"));
    let id = guest.id;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(guest)),
    ];
    feed(&shell, cx, events);
    holds_the_mac_up_only_at_work(&shell, id, cx);
}

#[gpui_kit::test]
fn an_agent_at_rest_does_not_hold_the_mac_up_and_one_that_waits_does(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let session = cx
        .update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| {
                let project = cockpit.register_project(Project::new("harbor", folder.path()), cx);
                cockpit.start_session(project, Choices::default(), window, cx)
            })
        })
        .unwrap();
    wait_until(cx, "the agent to run", |cx| {
        cx.update(|_, cx| quitting_warns(&cockpit, cx)).is_some()
    });
    holds_the_mac_up_only_at_work(&shell, session, cx);
}
