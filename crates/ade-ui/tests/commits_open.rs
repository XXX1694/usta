#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::BusEvent;
use ade_ui::{ids, layout_memory};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use support::history::{settle, told};
use support::pointer::bounds;
use support::repo::{Repo, git};
use support::{feed, frame, open, wait_until};

fn is_open(cx: &mut VisualTestContext) -> bool {
    bounds(cx, ids::COMMITS_FLOOR).is_some()
}

#[gpui_kit::test]
fn the_tree_is_open_by_itself_until_somebody_folds_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    assert!(
        bounds(cx, ids::COMMITS_FOLD).is_none(),
        "no project, no line"
    );
    let _told = told(&shell, Repo::new(), cx);
    wait_until(cx, "the tree", is_open);
    let hidden =
        |cx: &mut VisualTestContext| cx.update(|_, cx| layout_memory::current(cx).commits_hidden);
    assert!(!hidden(cx));
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    settle(cx);
    assert!(!is_open(cx) && hidden(cx), "folded by hand");
    let other = Repo::new();
    let atlas = ade_core::Project::new("atlas", &other.root);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(atlas.clone()))]);
    let cockpit = support::cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_project(atlas.id, cx));
    frame(cx);
    assert!(!is_open(cx), "in every project");
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    settle(cx);
    assert!(is_open(cx) && !hidden(cx));
}

#[gpui_kit::test]
fn a_folder_without_commits_is_one_line_until_the_first_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    std::fs::remove_dir_all(repo.root.join(".git")).unwrap();
    let told = told(&shell, repo, cx);
    let chronicle = shell.read_with(cx, |shell, _| shell.chronicle().clone());
    wait_until(cx, "the folder to be looked at", |cx| {
        chronicle.read_with(cx, |chronicle, _| chronicle.is_known())
    });
    frame(cx);
    assert!(bounds(cx, ids::COMMITS_FOLD).is_some() && !is_open(cx));
    git(&told.repo.root, &["init", "--quiet", "-b", "main"]);
    for _ in 0..5 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        frame(cx);
    }
    assert!(!is_open(cx), "a repository without a commit");
    told.repo.commit_all("first");
    wait_until(cx, "the tree by itself", is_open);
}

#[gpui_kit::test]
fn a_folded_line_opens_also_where_there_is_nothing_yet(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let repo = Repo::new();
    std::fs::remove_dir_all(repo.root.join(".git")).unwrap();
    let _told = told(&shell, repo, cx);
    wait_until(cx, "the folded line", |cx| {
        bounds(cx, ids::COMMITS_FOLD).is_some()
    });
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    wait_until(cx, "the offer to set up git", |cx| {
        bounds(cx, ids::COMMITS_SET_UP_GIT).is_some()
    });
    cx.update(|window, cx| window.click(ids::COMMITS_FOLD, cx));
    settle(cx);
    assert!(!is_open(cx));
    let kept = cx.update(|_, cx| layout_memory::current(cx));
    assert!(!kept.commits_hidden, "it was about this folder only");
}
