use std::cell::Cell;
use std::rc::Rc;

use ade_core::AgentStatus;
use ade_ui::ids;
use ade_ui::quit::{self, PATIENCE, Why};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::yard::desk;
use crate::support::{cockpit, frame, open, wait_until};

type Answer = Rc<Cell<Option<bool>>>;

fn asked(shell: &Entity<ade_ui::Shell>, why: Why, cx: &mut VisualTestContext) -> Answer {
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

fn asks(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, cx| window.has_active_dialog(cx))
}

fn told(cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(ids::QUESTION_ANSWER).is_some())
}

const SYSTEM: [Why; 3] = [Why::LogOut, Why::Restart, Why::ShutDown];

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
    cx.executor().advance_clock(PATIENCE);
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
