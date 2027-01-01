use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, BusRecv, Guest, Project, SessionId, TaskSession};
use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext};

use super::super::asks_in_sight;
use super::*;
use crate::cockpit::GitWork;
use crate::{Shell, ids};

const FOLDER: &str = "/work/shop";

#[test]
fn the_question_leaves_time_for_what_follows_a_yes() {
    assert_eq!(time_to_answer(false) + LAST_WORDS + LONGEST_SAVE, PATIENCE);
    assert_eq!(time_to_answer(true) + PUT_BACK, PATIENCE);
}

thread_local! {
    static UNFOLDED: Cell<usize> = const { Cell::new(0) };
}

fn counts(_: &Window) {
    UNFOLDED.set(UNFOLDED.get() + 1);
}

fn shell_at_work(
    status: AgentStatus,
    cx: &mut TestAppContext,
) -> (Entity<Cockpit>, SessionId, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    let built = Rc::new(RefCell::new(None));
    let slot = Rc::clone(&built);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(None, None, window, cx));
        *slot.borrow_mut() = Some(shell.read(cx).cockpit().clone());
        Root::new(shell, window, cx)
    });
    let cockpit: Entity<Cockpit> = built.borrow_mut().take().expect("the shell is built");
    let shop = Project::new("shop", FOLDER);
    let session = TaskSession::new("Round the total", "Round it", shop.root.clone())
        .with_project(shop.id)
        .with_agent_status(status)
        .with_guest(Guest::named("gemini", "Gemini CLI"));
    let id = session.id;
    let told = [
        BusEvent::Project(Arc::new(shop)),
        BusEvent::Session(Arc::new(session)),
    ];
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(told.into_iter().map(BusRecv::Event).collect(), cx);
    });
    cx.run_until_parked();
    (cockpit, id, cx)
}

#[gpui_kit::test]
fn a_folded_window_comes_up_with_the_question_by_every_way_out(cx: &mut TestAppContext) {
    let (cockpit, id, cx) = shell_at_work(AgentStatus::Working, cx);
    let shows = |cx: &mut VisualTestContext, way: &str| {
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
        assert_eq!(UNFOLDED.replace(0), 1, "{way}: it comes up once");
        cx.update(|window, cx| {
            assert!(window.has_active_dialog(cx), "{way} asks");
            window.click(ids::QUESTION_CANCEL, cx);
        });
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(!window.has_active_dialog(cx), "{way}: Cancel is a no");
        });
        let status =
            cockpit.read_with(cx, |view, _| view.state().session(id).unwrap().agent_status);
        assert_eq!(status, AgentStatus::Working, "{way}: the agent goes on");
    };
    for why in [Why::Asked, Why::LogOut, Why::Restart, Why::ShutDown] {
        let gone = cx.update(|window, cx| goes(&cockpit, why, counts, window, cx));
        shows(cx, &format!("{why:?}"));
        drop(gone);
    }
    let leaves = cx.update(|window, cx| asks_in_sight(&cockpit, counts, window, cx));
    assert!(!leaves);
    shows(cx, "the menu and its keys");
}

#[gpui_kit::test]
fn a_folded_window_stays_folded_when_nobody_works(cx: &mut TestAppContext) {
    let (cockpit, _, cx) = shell_at_work(AgentStatus::Idle, cx);
    let gone = cx.update(|window, cx| goes(&cockpit, Why::LogOut, counts, window, cx));
    cx.run_until_parked();
    drop(gone);
    cx.update(|window, cx| {
        asks_in_sight(&cockpit, counts, window, cx);
    });
    assert_eq!(UNFOLDED.get(), 0);
}

struct Desk<'a> {
    cockpit: Entity<Cockpit>,
    answer: Rc<Cell<Option<bool>>>,
    cx: &'a mut VisualTestContext,
}

fn while_git_works<'a>(why: Why, cx: &'a mut TestAppContext) -> Desk<'a> {
    cx.update(gpui_kit::init);
    let built = Rc::new(RefCell::new(None));
    let slot = Rc::clone(&built);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(None, None, window, cx));
        *slot.borrow_mut() = Some(shell.read(cx).cockpit().clone());
        Root::new(shell, window, cx)
    });
    let cockpit = built.borrow_mut().take().expect("the shell is built");
    let answer = Rc::new(Cell::new(None));
    let heard = Rc::clone(&answer);
    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, _| {
            assert!(cockpit.begin_review(Path::new(FOLDER), Some(GitWork::Merge)));
        });
        let goes = may_go(&cockpit, why, window, cx);
        cx.spawn(async move |_| heard.set(Some(goes.await)))
            .detach();
    });
    Desk {
        cockpit,
        answer,
        cx,
    }
}

impl Desk<'_> {
    fn waits(&mut self, time: Duration) {
        let step = Duration::from_millis(50);
        for _ in 0..time.as_millis() / step.as_millis() {
            self.cx.executor().advance_clock(step);
            self.cx.run_until_parked();
            self.cx.update(|window, cx| window.render_frame(cx));
        }
        self.cx.run_until_parked();
    }

    fn asks(&mut self) -> bool {
        self.cx.update(|window, cx| window.has_active_dialog(cx))
    }

    fn git_ends(&mut self) {
        self.cockpit.update(self.cx, |cockpit, cx| {
            cockpit.finish_review(Path::new(FOLDER), None, cx);
        });
    }
}

#[gpui_kit::test]
fn git_that_ends_in_a_moment_is_waited_for_without_a_word(cx: &mut TestAppContext) {
    let mut desk = while_git_works(Why::LogOut, cx);
    desk.waits(GIT_ENDS_SOON - Duration::from_millis(500));
    assert!(!desk.asks());
    assert_eq!(desk.answer.get(), None, "the Mac waits");
    desk.git_ends();
    desk.waits(Duration::from_millis(300));
    assert!(!desk.asks());
    assert_eq!(desk.answer.get(), Some(true));
}

#[gpui_kit::test]
fn a_question_about_git_goes_when_git_has_ended(cx: &mut TestAppContext) {
    let mut desk = while_git_works(Why::Restart, cx);
    desk.waits(GIT_ENDS_SOON + Duration::from_millis(500));
    assert!(desk.asks());
    assert_eq!(desk.answer.get(), None);
    desk.waits(Duration::from_secs(5));
    assert!(desk.asks());
    desk.git_ends();
    desk.waits(Duration::from_secs(1));
    assert!(!desk.asks());
    assert_eq!(
        desk.answer.get(),
        Some(true),
        "nothing is left to ask about"
    );
}

#[gpui_kit::test]
fn a_no_to_the_question_about_git_stays_a_no(cx: &mut TestAppContext) {
    let mut desk = while_git_works(Why::ShutDown, cx);
    desk.waits(GIT_ENDS_SOON + Duration::from_millis(500));
    desk.cx
        .update(|window, cx| window.click(ids::QUESTION_CANCEL, cx));
    desk.waits(Duration::from_secs(1));
    assert_eq!(desk.answer.get(), Some(false));
    desk.git_ends();
    desk.waits(Duration::from_secs(1));
    assert_eq!(desk.answer.get(), Some(false));
}

#[gpui_kit::test]
fn git_without_an_end_lets_the_mac_hear_a_no_in_time(cx: &mut TestAppContext) {
    let mut desk = while_git_works(Why::LogOut, cx);
    desk.waits(PATIENCE - LAST_WORDS - LONGEST_SAVE - Duration::from_millis(500));
    assert!(desk.asks());
    assert_eq!(desk.answer.get(), None);
    desk.waits(Duration::from_secs(1));
    assert_eq!(desk.answer.get(), Some(false));
    assert!(!desk.asks());
}
