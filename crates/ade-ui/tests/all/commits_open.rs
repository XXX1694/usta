use std::sync::Arc;

use crate::support::history::{settle, show_commits, told};
use crate::support::pointer::bounds;
use crate::support::repo::{Repo, git};
use crate::support::{self, feed, frame, open, wait_until};
use ade_core::BusEvent;
use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::ids;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};

fn is_open(cx: &mut VisualTestContext) -> bool {
    bounds(cx, ids::FLOOR_COMMITS).is_some()
}

#[gpui_kit::test]
fn the_tree_comes_when_it_is_called_and_stays_the_tab_in_every_project(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let _told = told(&shell, Repo::new(), cx);
    frame(cx);
    assert!(
        !is_open(cx),
        "Home has its overview until the tree is called"
    );
    assert!(bounds(cx, ids::ISLAND_PANEL).is_none());
    show_commits(&shell, cx);
    wait_until(cx, "the tree", is_open);
    let island = bounds(cx, ids::ISLAND_PANEL).unwrap();
    let tree = bounds(cx, ids::FLOOR_COMMITS).unwrap();
    assert!(tree.left() >= island.left() && tree.right() <= island.right());
    let other = Repo::new();
    let atlas = ade_core::Project::new("atlas", &other.root);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(atlas.clone()))]);
    let cockpit = support::cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_project(atlas.id, cx));
    settle(cx);
    assert!(is_open(cx), "beside the page of another project too");
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Project(atlas.id));
        assert_eq!(cockpit.panel_tab(), PanelTab::Commits);
    });
    cockpit.update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
    settle(cx);
    assert!(!is_open(cx), "put away by hand");
    cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    settle(cx);
    assert!(!is_open(cx), "it stays away on every page");
}

#[gpui_kit::test]
fn a_folder_without_commits_offers_git_until_the_first_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    std::fs::remove_dir_all(repo.root.join(".git")).unwrap();
    let told = told(&shell, repo, cx);
    show_commits(&shell, cx);
    wait_until(cx, "the offer to set up git", |cx| {
        bounds(cx, ids::COMMITS_SET_UP_GIT).is_some()
    });
    assert!(is_open(cx), "the tab is there, with the offer in it");
    git(&told.repo.root, &["init", "--quiet", "-b", "main"]);
    told.repo.commit_all("first");
    wait_until(cx, "the tree by itself", |cx| {
        bounds(cx, ids::COMMITS_SET_UP_GIT).is_none() && bounds(cx, ids::COMMITS_HERE).is_some()
    });
}

#[gpui_kit::test]
fn beside_home_the_island_offers_only_what_needs_no_session(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let told = told(&shell, Repo::new(), cx);
    let cockpit = support::cockpit(&shell, cx);
    let project = cockpit.read_with(cx, |cockpit, _| cockpit.state().projects()[0].clone());
    let chat = support::session(&project, "Basket", ade_core::AgentStatus::Idle);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(chat.clone()))]);
    support::open_session(&shell, cx, chat.id);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    cockpit.update(cx, |cockpit, cx| cockpit.show_home(cx));
    show_commits(&shell, cx);
    wait_until(cx, "the tree", is_open);
    let tabs = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, cx| cockpit.panel_tabs(cx).collect::<Vec<_>>())
    };
    let offered = tabs(cx);
    assert!(
        offered.iter().all(|tab| tab.is_of_the_project()) && offered.contains(&PanelTab::Commits),
        "a session that was open before adds nothing here: {offered:?}"
    );
    for tab in offered {
        cx.update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.pick_panel(tab, window, cx))
        });
        settle(cx);
        assert!(
            bounds(cx, ids::ISLAND_PANEL).is_some(),
            "{tab:?} keeps its island"
        );
    }
    drop(told);
}
