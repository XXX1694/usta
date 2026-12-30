use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::support::history::{Told, history, id, settle, show_commits, told, wait_for_commits};
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::repo::{Repo, commit_all, git, write};
use crate::support::wakeups::{UNTIL_IT_STANDS, live_for, pass, watch};
use crate::support::{self, command_said, feed, frame, open, wait_until};
use ade_core::{BusEvent, Store};
use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

fn desk(cx: &mut TestAppContext) -> (Entity<Shell>, Told, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    repo.write("src/total.rs", "fn total() {}\n");
    repo.commit_all("feat: count the basket");
    let told = told(&shell, repo, cx);
    show_commits(&shell, cx);
    wait_for_commits(&shell, 2, cx);
    (shell, told, cx)
}

fn is_shown(cx: &mut VisualTestContext, id: impl Into<gpui_kit::ElementId>) -> bool {
    bounds(cx, id).is_some()
}

#[gpui_kit::test]
fn the_history_of_the_open_project_stands_in_the_right_island(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let read = history(&shell, cx).unwrap();
    let top = bounds(cx, ids::commit(id(&read, 0))).unwrap();
    let next = bounds(cx, ids::commit(id(&read, 1))).unwrap();
    assert!(top.bottom() <= next.top() + px(0.5));
    let island = bounds(cx, ids::ISLAND_PANEL).unwrap();
    assert!(
        top.left() >= island.left() && top.right() <= island.right(),
        "a tab of the right island: {top:?} in {island:?}"
    );
    let named = bounds(cx, ids::PANEL_PROJECT).unwrap();
    assert!(named.top() < top.top(), "its head names the project");
    let names = ids::commit_names(id(&read, 0));
    assert!(!is_shown(cx, names.clone()), "the row above says my branch");
    git(&told.repo.root, &["branch", "--quiet", "other", "HEAD~1"]);
    git(&told.repo.root, &["tag", "v1"]);
    wait_until(cx, "the tag", |cx| is_shown(cx, names.clone()));
    let tall = bounds(cx, ids::commit(id(&read, 0))).unwrap();
    assert!(tall.size.height > next.size.height, "a tip says its names");
}

#[gpui_kit::test]
fn a_click_opens_a_commit_beside_the_tree_and_escape_leaves_it(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    bind(&shell, cx);
    let read = history(&shell, cx).unwrap();
    let tip = id(&read, 0);
    cx.update(|window, cx| window.click(ids::commit(tip), cx));
    wait_until(cx, "the files of the commit", |cx| {
        is_shown(cx, ids::commit_file("src/total.rs"))
    });
    settle(cx);
    let page = bounds(cx, ids::COMMIT_PAGE).unwrap();
    let row = bounds(cx, ids::commit(tip)).unwrap();
    assert!(page.right() < row.left(), "it is read beside the tree");
    assert!(
        is_shown(cx, ids::PANEL_HEAD) && is_shown(cx, ids::FLOOR_COMMITS),
        "the right island keeps its head and the tree"
    );
    cx.update(|window, cx| window.click(ids::COMMIT_CLOSE, cx));
    frame(cx);
    assert!(!is_shown(cx, ids::COMMIT_PAGE));
    told.cockpit
        .read_with(cx, |cockpit, _| assert_eq!(cockpit.commit_read(), None));
}

#[gpui_kit::test]
fn in_a_narrow_window_the_commit_takes_the_middle_and_the_tree_stays(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    support::open_session(&shell, cx, told.session.id);
    let tip = id(&history(&shell, cx).unwrap(), 0);
    told.cockpit.update(cx, |cockpit, cx| {
        cockpit.read_commit(told.project, tip, cx);
    });
    frame(cx);
    let page = bounds(cx, ids::COMMIT_PAGE).unwrap();
    assert!(is_shown(cx, ids::commit(tip)), "the tree is beside it");
    assert!(
        page.size.width >= px(430.),
        "the least a chat has: {page:?}"
    );
    support::open_session(&shell, cx, told.session.id);
    assert!(!is_shown(cx, ids::COMMIT_PAGE), "the session comes back");
}

#[gpui_kit::test]
fn the_tree_is_one_stop_and_arrows_walk_it(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    bind(&shell, cx);
    let read = history(&shell, cx).unwrap();
    cx.update(|window, cx| window.click(ids::commit(id(&read, 0)), cx));
    frame(cx);
    cx.update(|window, cx| {
        let (cockpit, trees) = (
            shell.read(cx).cockpit().clone(),
            shell.read(cx).trees().clone(),
        );
        trees.show(PanelTab::Commits, &cockpit, window, cx);
    });
    frame(cx);
    assert!(has_focus(cx, ids::COMMITS_KEYS));
    press(cx, "down");
    press(cx, "enter");
    let opened = |cx: &mut VisualTestContext| {
        told.cockpit
            .read_with(cx, |cockpit, _| cockpit.commit_read().map(|read| read.id))
    };
    assert_eq!(opened(cx), Some(id(&read, 1)));
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(opened(cx), Some(id(&read, 0)));
    press(cx, "escape");
    assert_eq!(opened(cx), None);
}

#[gpui_kit::test]
fn a_commit_made_in_the_terminal_takes_its_place_softly(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let before = id(&history(&shell, cx).unwrap(), 0);
    let rested = bounds(cx, ids::commit(before)).unwrap();
    told.repo.write("src/total.rs", "fn total() -> u32 { 3 }\n");
    told.repo.commit_all("fix: three is three");
    let read = wait_for_commits(&shell, 3, cx);
    let started = bounds(cx, ids::commit(before)).unwrap();
    assert!(
        started.top() < rested.top() + px(20.),
        "the old rows start where they stood"
    );
    cx.executor().advance_clock(Duration::from_millis(60));
    frame(cx);
    let old = bounds(cx, ids::commit(before)).unwrap();
    let new = bounds(cx, ids::commit(id(&read, 0))).unwrap();
    assert!(old.top() > started.top(), "they are on their way");
    assert!(
        (new.bottom() - old.top()).abs() < px(0.5),
        "the new one comes down with them and covers none"
    );
    assert_eq!(new.left(), old.left(), "nothing jumps sideways");
    settle(cx);
    let settled = bounds(cx, ids::commit(before)).unwrap();
    assert!(settled.top() > rested.top() + px(20.));
    assert!(is_shown(cx, ids::commit(id(&read, 0))));
}

#[gpui_kit::test]
fn a_resting_tree_asks_for_no_frames(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    told.repo.write("src/total.rs", "fn total() -> u32 { 3 }\n");
    told.repo.commit_all("fix: three is three");
    wait_for_commits(&shell, 3, cx);
    live_for(Duration::from_secs(1), cx);
    let heard = watch(&shell, cx);
    live_for(Duration::from_secs(2), cx);
    assert_eq!(heard.count(), 0);
}

#[gpui_kit::test]
fn a_new_commit_is_simply_there_with_reduce_motion(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let before = id(&history(&shell, cx).unwrap(), 0);
    let rested = bounds(cx, ids::commit(before)).unwrap();
    told.repo.write("src/total.rs", "fn total() -> u32 { 3 }\n");
    told.repo.commit_all("fix: three is three");
    wait_for_commits(&shell, 3, cx);
    frame(cx);
    let after = bounds(cx, ids::commit(before)).unwrap();
    assert!(after.top() > rested.top() + px(20.));
}

#[gpui_kit::test]
fn a_commit_of_an_agent_leads_to_its_session(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let store = Arc::new(Store::open_in_memory().unwrap());
    told.cockpit
        .update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    told.repo.write("a.txt", "a\n");
    told.repo.commit_all("feat: made by the agent");
    let read = wait_for_commits(&shell, 3, cx);
    let tip = id(&read, 0);
    let chronicle = shell.read_with(cx, |shell, _| shell.chronicle().clone());
    let maker = |cx: &mut VisualTestContext| {
        chronicle.read_with(cx, |chronicle, _| chronicle.maker_of(tip))
    };
    assert_eq!(maker(cx), None, "nobody has proved it yet");
    let said = format!("[main {}] feat: made by the agent", tip.short());
    let mut ran = command_said(&told.session, "git commit -F words", &said);
    ran.started_at = read.commit(0).unwrap().at();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(ran))]);
    wait_until(cx, "the maker of the commit", |cx| maker(cx).is_some());
    assert_eq!(maker(cx), Some(told.session.id));

    settle(cx);
    cx.update(|window, cx| window.click(ids::commit(tip), cx));
    wait_until(cx, "the page of the commit", |cx| {
        is_shown(cx, ids::COMMIT_MAKER)
    });
    settle(cx);
    cx.update(|window, cx| window.click(ids::COMMIT_MAKER, cx));
    frame(cx);
    told.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.shown_session(), Some(told.session.id));
    });
}

#[gpui_kit::test]
fn a_folder_without_git_offers_to_set_it_up(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let repo = Repo::new();
    std::fs::remove_dir_all(repo.root.join(".git")).unwrap();
    let _told = told(&shell, repo, cx);
    show_commits(&shell, cx);
    wait_until(cx, "the offer to set up git", |cx| {
        is_shown(cx, ids::COMMITS_SET_UP_GIT)
    });
    cx.update(|window, cx| window.click(ids::COMMITS_SET_UP_GIT, cx));
    wait_until(cx, "a repository", |cx| {
        !is_shown(cx, ids::COMMITS_SET_UP_GIT)
    });
}

#[gpui_kit::test]
fn a_project_whose_folder_is_gone_offers_to_find_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let repo = Repo::new();
    std::fs::rename(&repo.root, repo.root.with_extension("moved")).unwrap();
    let _told = told(&shell, repo, cx);
    show_commits(&shell, cx);
    wait_until(cx, "the way to the folder", |cx| {
        is_shown(cx, ids::fault_main(ids::COMMITS))
    });
    assert!(!is_shown(cx, ids::COMMITS_SET_UP_GIT));
    cx.update(|window, _| {
        let find = window.find(ids::fault_main(ids::COMMITS));
        assert_eq!(find.label(), Some("Find the folder…"));
    });
    cx.simulate_resize(size(px(1000.), px(700.)));
    frame(cx);
    cx.update(|window, _| {
        let floor = window.find(ids::FLOOR_COMMITS).bounds();
        for button in [ids::fault_main(ids::COMMITS), ids::fault_also(ids::COMMITS)] {
            let place = window.find(button).bounds();
            assert!(place.bottom() <= floor.bottom(), "{place:?} in {floor:?}");
        }
    });
}

#[gpui_kit::test]
fn a_repository_without_commits_says_so_and_wakes_up_with_the_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let repo = Repo::new();
    std::fs::remove_dir_all(repo.root.join(".git")).unwrap();
    git(&repo.root, &["init", "--quiet"]);
    let told = told(&shell, repo, cx);
    show_commits(&shell, cx);
    wait_until(cx, "an empty history", |cx| {
        is_shown(cx, ids::COMMITS_EMPTY)
    });
    wait_for_commits(&shell, 0, cx);
    told.repo.commit_all("first");
    let read = wait_for_commits(&shell, 1, cx);
    assert!(is_shown(cx, ids::commit(id(&read, 0))));
}

#[gpui_kit::test]
fn the_tree_goes_with_the_project_that_is_open(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let other = Repo::new();
    let atlas = ade_core::Project::new("atlas", &other.root);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(atlas.clone()))]);
    told.cockpit
        .update(cx, |cockpit, cx| cockpit.open_project(atlas.id, cx));
    wait_for_commits(&shell, 1, cx);
    told.cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    frame(cx);
    told.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Home);
    });
    assert_eq!(history(&shell, cx).unwrap().len(), 1, "Home keeps the last");
    support::open_session(&shell, cx, told.session.id);
    wait_for_commits(&shell, 2, cx);
}

#[gpui_kit::test]
fn a_worktree_of_an_agent_grows_beside_the_line_of_the_project(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let slot = told.repo.base.join("slot-1");
    let folder = slot.to_str().unwrap();
    let add = ["worktree", "add", "--quiet", "-b", "usta/login", folder];
    git(&told.repo.root, &add);
    write(&slot, "login.txt", "x\n");
    commit_all(&slot, "feat: sign in");
    let read = wait_for_commits(&shell, 3, cx);
    assert_eq!(read.lane(0), 1);
    assert_eq!(read.names(0)[0].text, "usta/login");
    assert_eq!(read.names(0)[0].folder.as_deref(), Some(slot.as_path()));
    assert_eq!(read.lane(1), 0, "the project stays in the first lane");
}

#[gpui_kit::test]
fn a_hover_on_a_pill_highlights_the_branch_of_its_folder(cx: &mut TestAppContext) {
    let (shell, told, cx) = desk(cx);
    let slot = told.repo.base.join("slot-hover");
    let folder = slot.to_str().unwrap();
    let add = ["worktree", "add", "--quiet", "-b", "usta/hover", folder];
    git(&told.repo.root, &add);
    write(&slot, "hover.txt", "x\n");
    commit_all(&slot, "feat: hover");
    wait_for_commits(&shell, 3, cx);
    let harbor = ade_core::Project::new("harbor", &told.repo.root).with_id(told.project);
    let mut agent = support::session(&harbor, "Hover branch", ade_core::AgentStatus::Idle);
    agent.project_root = slot.clone();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(agent.clone()))]);
    support::open_session(&shell, cx, agent.id);
    frame(cx);
    frame(cx);
    pass(UNTIL_IT_STANDS, cx);
    let tree = shell.read_with(cx, |shell, _| shell.trees().commits().clone());
    let pointed = |cx: &mut VisualTestContext| {
        tree.read_with(cx, |tree, _| tree.points_at().map(PathBuf::from))
    };
    assert_eq!(pointed(cx), None);
    cx.update(|window, cx| window.hover(ids::pill(agent.id), cx));
    frame(cx);
    assert_eq!(
        pointed(cx).as_deref(),
        Some(slot.as_path()),
        "the branch of its worktree lights up"
    );
    cx.update(|window, cx| window.hover(ids::STRIP_HOME, cx));
    frame(cx);
    assert_eq!(pointed(cx), None, "and goes when the pointer leaves");
}

#[gpui_kit::test]
fn the_demo_has_a_history_of_its_own(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    cx.update(|_, cx| ade_ui::demo::stand_here(cx));
    let (harbor, atlas) = (support::project("harbor_app"), support::project("atlas"));
    let first = harbor.id;
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Project(Arc::new(atlas)),
        ],
    );
    let cockpit = support::cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_project(first, cx));
    show_commits(&shell, cx);
    let read = history(&shell, cx).unwrap();
    assert!(read.len() > 5);
    cx.update(|window, cx| window.click(ids::commit(id(&read, 0)), cx));
    frame(cx);
    assert!(is_shown(cx, ids::commit_file("src/totals.py")));
}
