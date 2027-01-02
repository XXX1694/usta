use ade_ui::ids;
use ade_ui::project::ProjectTab;
use ade_words::demo as words;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Bounds, ElementId, Pixels, TestAppContext, px, size};

use crate::minute::{Set, begin};
use crate::support::frame;

fn bounds(set: &mut Set<'_>, id: impl Into<ElementId>) -> Bounds<Pixels> {
    let id = id.into();
    set.cx.update(|window, _| window.find(id).bounds())
}

#[gpui_kit::test]
fn a_project_of_the_demo_says_nothing_untrue_about_its_folder(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    set.until("the session", |set| set.star().is_some());
    let star = set.star().unwrap();
    let (project, slot) = set.cockpit.read_with(set.cx, |cockpit, _| {
        let session = cockpit.state().session(star).unwrap();
        (session.project_id.unwrap(), session.slot.unwrap())
    });
    let view = set
        .shell
        .read_with(set.cx, |shell, _| shell.project().clone());
    set.cockpit
        .update(set.cx, |cockpit, cx| cockpit.open_project(project, cx));
    frame(set.cx);
    view.update(set.cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
    frame(set.cx);
    assert!(set.sees(ids::worktree(slot)), "the copy of a session");
    assert!(!set.sees(ids::WORKTREES_TIDY), "nothing is removed there");
    view.update(set.cx, |view, cx| view.show(ProjectTab::Scenarios, cx));
    frame(set.cx);
    assert!(set.sees(ids::SCENARIOS_NONE));
}

#[gpui_kit::test]
fn the_smallest_window_shows_the_queue_while_the_demo_speaks_of_it(cx: &mut TestAppContext) {
    let mut set = begin(cx);
    set.cx.simulate_resize(size(px(880.), px(684.)));
    set.until("the evening", |set| {
        set.told() == words::they_work_at_night()
    });
    let tasks = set.cockpit.read_with(set.cx, |cockpit, _| {
        let tasks = cockpit.state().queue().tasks().iter();
        tasks.map(|task| task.id).collect::<Vec<_>>()
    });
    set.until("the queue in sight", |set| {
        let seen = bounds(set, ids::HOME_SCROLL);
        tasks.iter().all(|task| {
            let id = ids::queue_task(*task);
            set.sees(id.clone()) && {
                let task = bounds(set, id);
                task.top() >= seen.top() && task.bottom() <= seen.bottom()
            }
        })
    });
    set.until("the morning", |set| {
        set.told() == words::you_read_the_morning()
    });
    frame(set.cx);
    let (top, seen) = (
        bounds(&mut set, ids::HOME_TOP),
        bounds(&mut set, ids::HOME_SCROLL),
    );
    assert!(top.top() >= seen.top(), "the next act begins on top");
}
