use std::fs;
use std::path::{Path, PathBuf};

use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::repo::write;
use crate::support::settings::click;
use crate::support::yard::{Desk, desk};
use crate::support::{frame, open, wait_until};

fn left_in(desk: &Desk, branch: &str, file: &str, cx: &mut VisualTestContext) -> PathBuf {
    let before = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.selected_session().map(|it| it.id));
    assert!(desk.start(branch, cx));
    let (session, slot) = desk.started(before, cx);
    write(&slot, file, "only here\n");
    desk.finish(session, cx);
    slot
}

fn look(desk: &Desk, shell: &gpui_kit::Entity<ade_ui::Shell>, cx: &mut VisualTestContext) {
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    view.update(cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
}

fn is_there(id: impl Into<gpui_kit::ElementId>, cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(id).is_some())
}

fn asks_about(file: &str, cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, _| {
        window
            .try_find(ids::LEFT_BEHIND)
            .and_then(|list| list.label().map(|label| label.contains(file)))
            .unwrap_or_default()
    })
}

fn kept(desk: &Desk) -> Vec<PathBuf> {
    let pools = fs::read_dir(desk.pool()).unwrap().flatten();
    pools
        .filter_map(|pool| fs::read_dir(pool.path().join("kept")).ok())
        .flat_map(|shelf| shelf.flatten().map(|entry| entry.path()))
        .collect()
}

#[gpui_kit::test]
fn a_worktree_with_files_of_its_own_asks_before_it_goes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let slot = left_in(&desk, "usta/one", "setup.log", cx);
    look(&desk, &shell, cx);
    wait_until(cx, "the file to be counted", |cx| {
        is_there(ids::worktree_remove(1), cx)
    });

    click(ids::WORKTREES_TIDY, cx);
    wait_until(cx, "the question with the file", |cx| {
        asks_about("setup.log", cx)
    });
    cx.update(|window, _| {
        assert_eq!(window.find(ids::QUESTION_ANSWER).focused(), Some(true));
    });
    click(ids::QUESTION_CANCEL, cx);
    wait_until(cx, "the question to go", |cx| {
        !is_there(ids::LEFT_BEHIND, cx)
    });
    assert_eq!(
        fs::read_to_string(slot.join("setup.log")).unwrap(),
        "only here\n"
    );

    click(ids::worktree_remove(1), cx);
    wait_until(cx, "the question again", |cx| asks_about("setup.log", cx));
    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the worktree to go", |cx| {
        frame(cx);
        !slot.exists()
    });
    let kept = kept(&desk);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        fs::read_to_string(kept[0].join("setup.log")).unwrap(),
        "only here\n"
    );
    wait_until(cx, "the folder to be on the page", |cx| {
        is_there(ids::taken_out(&kept[0]), cx)
    });
    assert!(!is_there(ids::worktree(1), cx));
}

#[gpui_kit::test]
fn each_worktree_is_decided_by_itself_and_a_changed_one_stays(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let first = left_in(&desk, "usta/one", "setup.log", cx);
    let first_holder = first.clone();
    write(
        &first_holder,
        "src/app.txt",
        "edited, so nobody recycles it\n",
    );
    let second = left_in(&desk, "usta/two", "cache/mine.txt", cx);
    assert_ne!(first, second);
    crate::support::repo::git(&first, &["checkout", "--quiet", "--", "src/app.txt"]);
    look(&desk, &shell, cx);
    wait_until(cx, "both to be counted", |cx| {
        is_there(ids::worktree_remove(1), cx) && is_there(ids::worktree_remove(2), cx)
    });

    click(ids::WORKTREES_TIDY, cx);
    wait_until(cx, "the first question", |cx| asks_about("setup.log", cx));
    click(ids::QUESTION_OTHER, cx);
    wait_until(cx, "the second question", |cx| {
        asks_about("cache/mine.txt", cx)
    });
    assert!(!first.exists());

    write(&second, "cache/late.txt", "written while the person read\n");
    click(ids::QUESTION_OTHER, cx);
    wait_until(cx, "the refusal", |cx| desk.problem(cx).is_some());
    let said = desk.problem(cx).unwrap();
    assert!(said.contains("Nothing was removed"), "{said}");
    assert!(Path::new(&second).join("cache/late.txt").exists());
    assert!(kept(&desk).is_empty());
}

#[gpui_kit::test]
fn a_worktree_that_would_lose_an_edit_is_not_given_away_and_the_reason_is_told(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let slot = left_in(&desk, "usta/one", "cache/warm.bin", cx);
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    view.update(cx, |view, cx| view.set_slot_limit(desk.project, 1, cx));
    wait_until(cx, "the limit to be saved", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .setup(desk.project)
                .is_some_and(|setup| setup.config.worktrees.slots == 1)
        })
    });
    let hide = ["update-index", "--assume-unchanged", "src/app.txt"];
    crate::support::repo::git(&slot, &hide);
    write(&slot, "src/app.txt", "my own port\n");

    assert!(desk.start("usta/two", cx));
    wait_until(cx, "the reason", |cx| desk.problem(cx).is_some());
    let said = desk.problem(cx).unwrap();
    assert!(said.contains("holds files of yours"), "{said}");
    look(&desk, &shell, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.review_worktrees(desk.project, true, cx);
    });
    wait_until(cx, "another look", |cx| {
        frame(cx);
        desk.cockpit
            .read_with(cx, |cockpit, _| !cockpit.is_surveying(desk.project))
    });
    assert!(desk.problem(cx).is_some(), "it is still so");
    assert_eq!(
        fs::read_to_string(slot.join("src/app.txt")).unwrap(),
        "my own port\n"
    );

    let show = ["update-index", "--no-assume-unchanged", "src/app.txt"];
    crate::support::repo::git(&slot, &show);
    crate::support::repo::git(&slot, &["checkout", "--quiet", "--", "src/app.txt"]);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.review_worktrees(desk.project, false, cx);
    });
    wait_until(cx, "the reason to go", |cx| desk.problem(cx).is_none());
}
