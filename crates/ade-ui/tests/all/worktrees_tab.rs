use ade_ui::ids;
use ade_ui::project::ProjectTab;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::repo::{commit_all, write};
use crate::support::settings::click;
use crate::support::wakeups::pass;
use crate::support::yard::{branch_of, desk};
use crate::support::{frame, open, wait_until};

const FOLDS: usize = 40;

#[gpui_kit::test]
fn the_worktrees_tab_lists_them_keeps_the_limit_and_removes_the_unused(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    view.update(cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
    wait_until(cx, "the tab to learn that this is a repository", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .worktrees(desk.project)
                .is_some_and(|known| known.repository && known.base.as_deref() == Some("main"))
        })
    });
    cx.update(|window, _| {
        assert!(window.find(ids::WORKTREES).visible());
        assert!(window.find(ids::WORKTREES_LIMIT).visible());
        assert!(window.try_find(ids::worktree(1)).is_none());
    });

    view.update(cx, |view, cx| view.set_slot_limit(desk.project, 1, cx));
    wait_until(cx, "the limit to be saved", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .setup(desk.project)
                .is_some_and(|setup| setup.config.worktrees.slots == 1)
        })
    });
    let saved = std::fs::read_to_string(desk.repo.root.join(".ade/config.toml")).unwrap();
    assert!(
        saved.contains("[worktrees]") && saved.contains("slots = 1"),
        "{saved}"
    );

    assert!(desk.start("usta/one", cx));
    let (one, slot) = desk.started(None, cx);
    assert!(desk.start("usta/two", cx));
    wait_until(cx, "the full pool to be explained", |cx| {
        desk.problem(cx).is_some()
    });
    assert!(desk.problem(cx).unwrap().contains("in use"));
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.state().sessions().len(), 1);
        assert!(!cockpit.preparing_slot());
    });

    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.open_project(desk.project, cx);
        cockpit.review_worktrees(desk.project, true, cx);
    });
    wait_until(cx, "the worktree to be measured", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.worktrees(desk.project).is_some_and(|known| {
                known.slots.len() == 1 && known.slots[0].bytes.is_some_and(|bytes| bytes > 0)
            })
        })
    });
    cx.update(|window, _| {
        assert!(window.find(ids::worktree(1)).visible());
        assert!(window.find(ids::fault(ids::WORKTREE)).visible());
        assert!(window.try_find(ids::worktree_told(1)).is_none());
    });
    click(ids::worktree_opens(1), cx);
    pass(FOLDS, cx);
    cx.update(|window, _| {
        for act in [ids::worktree_session(1), ids::worktree_folder(1)] {
            assert!(window.find(act).visible(), "the row opens in its place");
        }
    });
    click(ids::worktree_opens(1), cx);
    pass(FOLDS, cx);
    cx.update(|window, _| assert!(window.try_find(ids::worktree_told(1)).is_none()));

    click(ids::WORKTREES_TIDY, cx);
    wait_until(cx, "the list to be read again", |cx| {
        frame(cx);
        desk.problem(cx).is_none()
    });
    assert!(slot.exists(), "a worktree in use is never removed");

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(one, cx));
    frame(cx);
    desk.finish(one, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    click(ids::WORKTREES_TIDY, cx);
    wait_until(cx, "the unused worktree to be removed", |cx| {
        frame(cx);
        !slot.exists()
    });
    wait_until(cx, "the list to be empty", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .worktrees(desk.project)
                .is_some_and(|known| known.slots.is_empty())
        })
    });
    assert_eq!(branch_of(&desk.repo.root), "main");
}

#[gpui_kit::test]
fn a_worktree_left_with_commits_is_merged_from_the_list_or_the_refusal_is_explained(
    cx: &mut TestAppContext,
) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    assert!(desk.start("usta/left", cx));
    let (left, slot) = desk.started(None, cx);
    write(&slot, "src/app.txt", "app, finished\n");
    commit_all(&slot, "finish the app");
    desk.finish(left, cx);
    let ahead = |cx: &mut VisualTestContext| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .worktrees(desk.project)
                .and_then(|known| known.slots.first().map(|row| row.slot.ahead))
        })
    };

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(desk.project, cx));
    frame(cx);
    view.update(cx, |view, cx| view.show(ProjectTab::Worktrees, cx));
    wait_until(cx, "the commit to be counted", |cx| {
        frame(cx);
        ahead(cx) == Some(1)
    });

    desk.repo
        .write("src/app.txt", "app, edited in the project folder\n");
    click(ids::worktree_merge(1), cx);
    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the refusal to be explained", |cx| {
        desk.problem(cx).is_some()
    });
    assert!(
        desk.problem(cx).unwrap().contains("uncommitted changes"),
        "{:?}",
        desk.problem(cx)
    );
    assert_eq!(ahead(cx), Some(1));
    cx.update(|window, _| assert!(window.find(ids::fault(ids::WORKTREE)).visible()));

    desk.repo.git(&["checkout", "--", "src/app.txt"]);
    click(ids::worktree_merge(1), cx);
    cx.update(|window, cx| window.press("enter", cx));
    wait_until(cx, "the worktree to be merged", |cx| {
        frame(cx);
        ahead(cx) == Some(0)
    });
    assert!(desk.problem(cx).is_none());
    assert_eq!(
        std::fs::read_to_string(desk.repo.root.join("src/app.txt")).unwrap(),
        "app, finished\n"
    );
    cx.update(|window, _| {
        assert!(window.try_find(ids::worktree_merge(1)).is_none());
        assert!(window.try_find(ids::fault(ids::WORKTREE)).is_none());
    });
}

#[gpui_kit::test]
fn a_full_house_is_not_told_any_more_once_there_is_room(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let view = shell.read_with(cx, |shell, _| shell.project().clone());
    view.update(cx, |view, cx| view.set_slot_limit(desk.project, 1, cx));
    wait_until(cx, "the limit to be saved", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .setup(desk.project)
                .is_some_and(|setup| setup.config.worktrees.slots == 1)
        })
    });
    assert!(desk.start("usta/one", cx));
    let (one, _) = desk.started(None, cx);
    assert!(desk.start("usta/two", cx));
    wait_until(cx, "the full pool to be explained", |cx| {
        desk.problem(cx).is_some()
    });

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(one, cx));
    frame(cx);
    desk.finish(one, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.review_worktrees(desk.project, false, cx);
    });

    wait_until(cx, "the problem to go", |cx| desk.problem(cx).is_none());
}
