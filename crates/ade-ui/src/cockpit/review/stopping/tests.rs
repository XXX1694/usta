use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::Root;
use gpui_kit::{AppContext as _, Entity, TestAppContext, VisualTestContext};

use super::*;
use crate::Shell;

const FOLDER: &str = "/work/shop";
const A_MOMENT: Duration = Duration::from_millis(100);

fn cockpit(cx: &mut TestAppContext) -> (Entity<Cockpit>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    let built = Rc::new(RefCell::new(None));
    let slot = Rc::clone(&built);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let shell = cx.new(|cx| Shell::new(None, None, window, cx));
        *slot.borrow_mut() = Some(shell.read(cx).cockpit().clone());
        Root::new(shell, window, cx)
    });
    let cockpit = built.borrow_mut().take().expect("the shell is built");
    (cockpit, cx)
}

fn begins(cockpit: &Entity<Cockpit>, work: GitWork, cx: &mut VisualTestContext) {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.may_be_stopped(Path::new(FOLDER), Some(work), cx);
    });
    cx.run_until_parked();
}

fn runs_long(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> Option<RunsLong> {
    cockpit.read_with(cx, |cockpit, cx| {
        cockpit.runs_long_in(Path::new(FOLDER), cx)
    })
}

fn passes(time: Duration, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(time);
    cx.run_until_parked();
}

#[gpui_kit::test]
fn the_window_is_woken_by_itself_once_a_commit_has_run_long(cx: &mut TestAppContext) {
    let (cockpit, cx) = cockpit(cx);
    let woken = Rc::new(Cell::new(0_usize));
    let heard = Rc::clone(&woken);
    let _watching = cx.update(|_, cx| cx.observe(&cockpit, move |_, _| heard.set(heard.get() + 1)));
    begins(&cockpit, GitWork::Commit, cx);
    let at_the_start = woken.get();

    passes(waits::GIT_RUNS_LONG - A_MOMENT, cx);
    assert_eq!(woken.get(), at_the_start, "nobody is woken before the time");
    assert_eq!(runs_long(&cockpit, cx), None);

    passes(A_MOMENT * 2, cx);
    assert_eq!(woken.get(), at_the_start + 1, "nobody touched the window");
    let offered = RunsLong {
        work: GitWork::Commit,
        is_stopping: false,
    };
    assert_eq!(runs_long(&cockpit, cx), Some(offered));
}

#[gpui_kit::test]
fn a_merge_is_not_offered_to_be_stopped(cx: &mut TestAppContext) {
    let (cockpit, cx) = cockpit(cx);
    begins(&cockpit, GitWork::Merge, cx);

    passes(waits::GIT_RUNS_LONG * 2, cx);

    assert_eq!(runs_long(&cockpit, cx), None);
}
