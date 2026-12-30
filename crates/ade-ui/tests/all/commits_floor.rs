use std::path::PathBuf;
use std::sync::Arc;

use crate::support::history::{Told, history, id, settle, show_commits, told, wait_for_commits};
use crate::support::island;
use crate::support::keys::{bind, has_focus};
use crate::support::pointer::bounds;
use crate::support::repo::{Repo, commit_all, git, write};
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, open_session, wait_until};
use ade_core::{AgentStatus, BusEvent, TaskSession};
use ade_ui::cockpit::PanelTab;
use ade_ui::shortcuts::ToggleCommits;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Bounds, Entity, Pixels, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px,
    size,
};

fn desk(cx: &mut TestAppContext) -> (Entity<Shell>, Told, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let told = told(&shell, Repo::new(), cx);
    show_commits(&shell, cx);
    wait_for_commits(&shell, 1, cx);
    (shell, told, cx)
}

fn slot(told: &Told, name: &str) -> PathBuf {
    let folder = told.repo.base.join(name);
    let place = folder.to_str().unwrap();
    let branch = format!("usta/{name}");
    let add = ["worktree", "add", "--quiet", "-b", &branch, place];
    git(&told.repo.root, &add);
    folder
}

fn work_in(
    shell: &Entity<Shell>,
    told: &Told,
    folder: PathBuf,
    cx: &mut VisualTestContext,
) -> TaskSession {
    let mut session = told.session.clone();
    session.id = ade_core::SessionId::new();
    session.project_root = folder;
    session.agent_status = AgentStatus::Working;
    feed(
        shell,
        cx,
        vec![BusEvent::Session(Arc::new(session.clone()))],
    );
    session
}

fn place(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    bounds(cx, id).unwrap_or_else(|| panic!("{id} is not in the window"))
}

fn scroll(cx: &mut VisualTestContext, by: Pixels) {
    let position = place(cx, ids::COMMITS_SCROLL).center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), -by)),
        ..ScrollEvent::default()
    });
    frame(cx);
}

fn said(cx: &mut VisualTestContext, id: &'static str) -> String {
    cx.update(|window, _| window.find(id).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn where_i_am_never_scrolls_away_and_leads_back(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    for number in 0..40 {
        told.repo.write("a.txt", &format!("{number}\n"));
        told.repo.commit_all(&format!("step {number}"));
    }
    let read = wait_for_commits(&shell, 41, cx);
    let tip = ids::commit(id(&read, 0));
    let (head, row) = (place(cx, ids::PANEL_PROJECT), place(cx, ids::COMMITS_HERE));
    assert_eq!(row.size.height, px(28.));
    assert!(
        row.top() >= head.bottom() && row.top() < head.bottom() + px(12.),
        "right under the name of the project: {row:?} under {head:?}"
    );
    scroll(cx, px(700.));
    assert!(
        bounds(cx, tip.clone()).is_none(),
        "the newest is out of sight"
    );
    assert_eq!(place(cx, ids::COMMITS_HERE), row, "and the row stays");
    cx.update(|window, cx| window.click(ids::COMMITS_HERE, cx));
    frame(cx);
    let back = bounds(cx, tip).unwrap();
    assert!(back.top() >= row.bottom() - px(1.), "a click leads to it");
}

#[gpui_kit::test]
fn i_am_on_the_branch_of_the_open_session(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let here = |cx: &mut VisualTestContext| {
        let read = history(&shell, cx).unwrap();
        (read.branch().unwrap().to_owned(), read.head())
    };
    assert_eq!(here(cx).0, "main", "no session is open");
    let folder = slot(&told, "login");
    write(&folder, "login.txt", "x\n");
    commit_all(&folder, "sign in");
    let session = work_in(&shell, &told, folder, cx);
    wait_for_commits(&shell, 2, cx);
    open_session(&shell, cx, session.id);
    wait_until(cx, "the branch of the open session", |cx| {
        here(cx).0 == "usta/login"
    });
    let read = history(&shell, cx).unwrap();
    assert_eq!(
        read.head(),
        Some(id(&read, 0)),
        "the ring is on its newest commit"
    );
    assert_eq!(read.lane(0), 0);
    assert_eq!(said(cx, ids::COMMITS_HERE), "usta/login");
    told.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    wait_until(cx, "the branch of the folder again", |cx| {
        here(cx).0 == "main"
    });
}

#[gpui_kit::test]
fn arrows_stand_beside_the_branch_and_in_the_head_while_the_files_are_shown(
    cx: &mut TestAppContext,
) {
    let (shell, told, cx) = desk(cx);
    let arrows = || ids::branch_distance("main");
    let server = told.repo.base.join("server.git");
    let there = server.to_str().unwrap();
    git(&told.repo.base, &["init", "--quiet", "--bare", there]);
    git(&told.repo.root, &["remote", "add", "origin", there]);
    git(&told.repo.root, &["push", "--quiet", "origin", "main"]);
    told.repo.write("a.txt", "x\n");
    told.repo.commit_all("not pushed");
    wait_for_commits(&shell, 2, cx);
    wait_until(cx, "the arrow", |cx| bounds(cx, arrows()).is_some());
    assert!(bounds(cx, ids::COMMITS_DISTANCE).is_none(), "said once");
    told.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Files, cx));
    settle(cx);
    assert!(bounds(cx, ids::COMMITS_HERE).is_none());
    assert!(
        bounds(cx, ids::COMMITS_DISTANCE).is_some(),
        "the head of the island says it while the tree is not shown"
    );
}

#[gpui_kit::test]
fn one_row_unfolds_the_other_branches_and_folds_them(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    assert!(bounds(cx, ids::COMMITS_MORE).is_none(), "nothing is folded");
    let folder = slot(&told, "side");
    for number in 0..6 {
        git(
            &folder,
            &[
                "checkout",
                "--quiet",
                "-b",
                &format!("side-{number}"),
                "main",
            ],
        );
        write(&folder, "side.txt", &format!("{number}\n"));
        commit_all(&folder, &format!("side {number}"));
    }
    let few = wait_for_commits(&shell, 4, cx);
    assert_eq!(few.folded(), 4, "side-0 to side-2 and the empty usta/side");
    assert!(few.width() <= 4);
    assert_eq!(said(cx, ids::COMMITS_MORE), "4 more branches");
    let more = place(cx, ids::COMMITS_MORE);
    assert!(more.bottom() <= place(cx, ids::FLOOR_COMMITS).bottom());
    cx.update(|window, cx| window.click(ids::COMMITS_MORE, cx));
    let every = wait_for_commits(&shell, 7, cx);
    assert!(every.shows_every_branch());
    cx.update(|window, cx| window.click(ids::COMMITS_MORE, cx));
    wait_for_commits(&shell, 4, cx);
}

#[gpui_kit::test]
fn the_tree_has_the_whole_island_under_its_head(cx: &mut TestAppContext) {
    let (_shell, _told, cx) = desk(cx);
    for (wide, high) in [(1440., 900.), (880., 640.)] {
        cx.simulate_resize(size(px(wide), px(high)));
        pass(30, cx);
        let (floor, head) = (place(cx, ids::FLOOR_COMMITS), place(cx, ids::PANEL_HEAD));
        let island = place(cx, ids::ISLAND_PANEL);
        assert_eq!(floor.top(), head.bottom(), "at {wide}");
        assert!(
            (island.bottom() - floor.bottom()).abs() <= px(1.),
            "at {wide}"
        );
        assert_eq!(island.right(), px(wide - island::EDGE), "at {wide}");
        let below = place(cx, ids::BAR).top() - island.bottom();
        let gap = px(island::gap(wide));
        assert!(
            (below - gap).abs() <= px(1.),
            "only the gap under it: {below}"
        );
    }
}

#[gpui_kit::test]
fn the_command_puts_the_tree_away_and_brings_it_with_the_keyboard(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    bind(&shell, cx);
    let toggle = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.dispatch_action(Box::new(ToggleCommits), cx));
        settle(cx);
    };
    toggle(cx);
    assert!(bounds(cx, ids::FLOOR_COMMITS).is_none());
    assert!(bounds(cx, ids::ISLAND_PANEL).is_none(), "the island went");
    toggle(cx);
    assert!(bounds(cx, ids::FLOOR_COMMITS).is_some());
    assert!(has_focus(cx, ids::COMMITS_KEYS));
    told.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.panel_tab(), PanelTab::Commits);
    });
}

#[gpui_kit::test]
fn a_rebase_while_the_tree_is_open_is_drawn_as_it_is(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let folder = slot(&told, "login");
    for (file, subject) in [("one.txt", "first try"), ("two.txt", "second try")] {
        write(&folder, file, "x\n");
        commit_all(&folder, subject);
    }
    told.repo.write("main.txt", "x\n");
    told.repo.commit_all("main went on");
    let session = work_in(&shell, &told, folder.clone(), cx);
    open_session(&shell, cx, session.id);
    wait_until(cx, "the line of the session", |cx| {
        history(&shell, cx)
            .is_some_and(|read| read.len() == 4 && read.branch() == Some("usta/login"))
    });
    let before = history(&shell, cx).unwrap();
    assert_eq!(before.width(), 2);
    let old = before.head().unwrap();
    git(&folder, &["rebase", "--quiet", "main"]);
    wait_until(cx, "the rebased branch", |cx| {
        history(&shell, cx).is_some_and(|read| read.head() != Some(old) && read.len() == 4)
    });
    settle(cx);
    let after = history(&shell, cx).unwrap();
    assert_eq!(after.width(), 1, "one line again");
    assert!(after.place_of(old).is_none());
    assert!(bounds(cx, ids::commit(old)).is_none());
    assert!(bounds(cx, ids::commit(after.head().unwrap())).is_some());
}

#[gpui_kit::test]
fn a_name_that_goes_up_to_the_new_commit_moves_no_row_at_once(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let folder = slot(&told, "login");
    work_in(&shell, &told, folder.clone(), cx);
    write(&folder, "one.txt", "x\n");
    commit_all(&folder, "first");
    let before = wait_for_commits(&shell, 2, cx);
    settle(cx);
    let (tip, main) = (ids::commit(id(&before, 0)), ids::commit(id(&before, 1)));
    let rested = bounds(cx, main.clone()).unwrap();
    assert_eq!(
        bounds(cx, tip).unwrap().size.height,
        px(46.),
        "it has a name"
    );
    write(&folder, "two.txt", "x\n");
    commit_all(&folder, "second");
    wait_for_commits(&shell, 3, cx);
    let started = bounds(cx, main.clone()).unwrap();
    assert!(
        (started.top() - rested.top()).abs() < px(1.),
        "{started:?} {rested:?}"
    );
    settle(cx);
    assert_eq!(bounds(cx, main).unwrap().top(), rested.top() + px(28.));
}
