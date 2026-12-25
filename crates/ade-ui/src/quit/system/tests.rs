use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use gpui_kit::base::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext};

use super::*;
use crate::cockpit::GitWork;
use crate::{Shell, ids};

const FOLDER: &str = "/work/shop";

#[test]
fn the_question_leaves_time_for_what_follows_a_yes() {
    assert_eq!(time_to_answer(false) + LAST_WORDS + LONGEST_SAVE, PATIENCE);
    assert_eq!(time_to_answer(true) + PUT_BACK, PATIENCE);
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
