use std::time::Duration;

use ade_ui::cockpit::{GitAction, GitWork};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::review::Desk;
use crate::support::server::{shared, started, tips};
use crate::support::settings::click;

const LONG: Duration = Duration::from_millis(3_100);
const HANGS: &str = "sleep 600\n";

fn begins(desk: &Desk, action: GitAction, cx: &mut VisualTestContext) {
    let started = desk
        .cockpit
        .update(cx, |cockpit, cx| cockpit.git_act(desk.session, action, cx));
    assert!(started);
    draws(desk, cx);
}

fn draws(desk: &Desk, cx: &mut VisualTestContext) {
    desk.cockpit.update(cx, |_, cx| cx.notify());
    cx.update(|window, cx| window.render_frame(cx));
}

fn time_passes_while_git_runs(desk: &Desk, cx: &mut VisualTestContext) {
    let executor = cx.executor();
    let clock = executor.dispatcher().as_test().unwrap().scheduler().clock();
    clock.advance(LONG);
    draws(desk, cx);
}

fn runs_long(desk: &Desk, cx: &mut VisualTestContext) -> Option<(GitWork, bool)> {
    desk.cockpit.read_with(cx, |cockpit, cx| {
        let long = cockpit.git_runs_long(desk.session, cx)?;
        Some((long.work, long.is_stopping))
    })
}

fn told(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, _| {
        let row = window.try_find(ids::CHANGES_STOPPING)?;
        row.label().map(str::to_owned)
    })
}

#[gpui_kit::test]
fn a_commit_that_runs_long_offers_to_stop_and_is_stopped_by_hand(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    desk.edit(cx);
    desk.hook("pre-commit", HANGS);
    let before = desk.repo.git(&["rev-parse", "HEAD"]);

    begins(&desk, GitAction::Commit("Notes".to_owned()), cx);
    assert_eq!(
        runs_long(&desk, cx),
        None,
        "a commit of a moment offers nothing"
    );
    assert_eq!(told(cx), None);
    time_passes_while_git_runs(&desk, cx);
    assert_eq!(runs_long(&desk, cx), Some((GitWork::Commit, false)));
    assert_eq!(told(cx).as_deref(), Some("The commit is still running"));

    cx.update(|window, cx| window.click(ids::CHANGES_STOP, cx));
    assert_eq!(runs_long(&desk, cx), Some((GitWork::Commit, true)));
    desk.wait_for_git(cx);

    let stopped = "Stopped. Nothing was committed, your message is kept.";
    assert_eq!(desk.note(cx), Some((stopped.to_owned(), false)));
    assert_eq!(desk.repo.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(told(cx), None, "the offer leaves with the commit");
    assert_eq!(runs_long(&desk, cx), None);
}

#[gpui_kit::test]
fn a_push_that_runs_long_is_stopped_by_hand(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    shared(&desk);
    desk.repo.write("mine.txt", "mine\n");
    desk.repo.commit_all("mine");
    desk.hook("pre-push", HANGS);
    let (_, there_before) = tips(&desk);

    begins(&desk, GitAction::Push, cx);
    time_passes_while_git_runs(&desk, cx);
    assert_eq!(told(cx).as_deref(), Some("The push is still running"));

    click(ids::CHANGES_STOP, cx);
    desk.wait_for_git(cx);

    let stopped = "Stopped. Your commits are safe on this Mac.";
    assert_eq!(desk.note(cx), Some((stopped.to_owned(), false)));
    let (mine, there) = tips(&desk);
    assert_eq!(there, there_before, "nothing arrived at the server");
    assert_ne!(mine, there, "and the commit is still here");
}

#[gpui_kit::test]
fn a_refusal_that_comes_while_somebody_stops_is_still_told(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);

    begins(&desk, GitAction::Push, cx);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.stop_git(desk.session, cx));
    desk.wait_for_git(cx);

    let (said, has_failed) = desk.note(cx).expect("the push without a server is told");
    assert!(has_failed, "{said}");
    assert!(!said.starts_with("Stopped"), "{said}");
}

#[gpui_kit::test]
fn a_commit_nobody_stops_says_what_it_always_said(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    desk.edit(cx);
    desk.hook("pre-commit", "echo no >&2\nexit 1\n");

    let refused = GitAction::Commit("Notes".to_owned());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.git_act(desk.session, refused, cx));
    desk.wait_for_git(cx);

    let (_, has_failed) = desk.note(cx).expect("the hook is told");
    assert!(has_failed, "a refusal stays a fault");
    assert_eq!(runs_long(&desk, cx), None);
}
