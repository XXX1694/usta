use std::fs;
use std::sync::Arc;

use ade_core::BusEvent;
use ade_core::BusRecv;
use ade_core::forge::{Pr, PrState};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::forge::{Server, followed, pr_42};
use crate::support::repo::git;
use crate::support::review::Desk;
use crate::support::settings::click;
use crate::support::{frame, wait_until};

const NEW: &str = "prices.txt";

fn works_in_a_copy(desk: &Desk, cx: &mut VisualTestContext) {
    let branch = desk.repo.git(&["branch", "--show-current"]);
    let copy = desk.repo.base.join("slot-1");
    desk.repo.git(&["switch", "--quiet", "main"]);
    desk.repo.git(&[
        "worktree",
        "add",
        "--quiet",
        copy.to_str().unwrap(),
        &branch,
    ]);
    desk.cockpit.update(cx, |cockpit, cx| {
        let known = cockpit.state().session(desk.session).unwrap();
        let mut moved = known.as_ref().clone();
        moved.project_root = copy.canonicalize().unwrap();
        moved.updated_at += chrono::Duration::milliseconds(5);
        let told = BusRecv::Event(BusEvent::Session(Arc::new(moved)));
        cockpit.receive(vec![told], cx);
    });
    frame(cx);
}

fn closes_the_panel(desk: &Desk, cx: &mut VisualTestContext) {
    desk.cockpit.update(cx, |cockpit, cx| {
        if cockpit.panel_shown() {
            cockpit.toggle_panel(cx);
        }
    });
    frame(cx);
}

fn is_a_commit_ahead(desk: &Desk) {
    let place = desk.repo.git(&["remote", "get-url", "origin"]);
    git(&desk.repo.base, &["init", "--quiet", "--bare", &place]);
    desk.repo.write(NEW, "latte 1350\n");
    desk.repo.git(&["add", NEW]);
    desk.repo.git(&["commit", "--quiet", "-m", "Prices"]);
    desk.repo.git(&["push", "--quiet", "origin", "main"]);
    desk.repo.git(&["reset", "--quiet", "--hard", "HEAD~1"]);
}

fn told(cx: &mut VisualTestContext) -> String {
    told_at(ids::SESSION_TAKING, cx)
}

fn told_at(line: &'static str, cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| {
        let line = window.try_find(line);
        let line = line.and_then(|line| line.label().map(ToOwned::to_owned));
        line.unwrap_or_default()
    })
}

fn is_merged(server: &Server, desk: &Desk, cx: &mut VisualTestContext) {
    server.says(Ok(Pr {
        state: PrState::Merged,
        ..pr_42(&[])
    }));
    desk.cockpit.update(cx, |cockpit, _| {
        cockpit.look_at_the_pr_again(desk.session);
    });
}

#[gpui_kit::test]
fn what_was_merged_comes_into_the_project_by_one_button(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[]));
    let (desk, _shell, cx) = followed(cx, &server);
    works_in_a_copy(&desk, cx);
    closes_the_panel(&desk, cx);
    is_a_commit_ahead(&desk);
    assert_eq!(told(cx), "", "it is not merged yet");
    is_merged(&server, &desk, cx);
    let lags = "PR merged into main. The project folder still has the old files";
    wait_until(cx, "the project to lag", |cx| told(cx) == lags);
    let new = desk.repo.root.join(NEW);
    assert!(!new.exists(), "nothing comes by itself");

    let tracked = desk.repo.git(&["ls-files"]);
    let tracked = tracked.lines().next().unwrap().to_owned();
    let before = fs::read(desk.repo.root.join(&tracked)).unwrap();
    desk.repo.write(&tracked, "mine\n");
    click(ids::SESSION_TAKE, cx);
    let loose = "1 file in the project folder is not committed";
    wait_until(cx, "the honest reason", |cx| told(cx) == loose);
    assert!(!new.exists());

    fs::write(desk.repo.root.join(&tracked), before).unwrap();
    click(ids::SESSION_TAKE, cx);
    let came = "1 new commit in the project folder";
    wait_until(cx, "the commit to come", |cx| told(cx) == came);
    assert_eq!(fs::read_to_string(new).unwrap(), "latte 1350\n");
}

#[gpui_kit::test]
fn the_end_of_the_road_offers_the_same_button(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[]));
    let (desk, _shell, cx) = followed(cx, &server);
    works_in_a_copy(&desk, cx);
    is_a_commit_ahead(&desk);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    assert_eq!(told_at(ids::CHANGES_TAKING, cx), "", "it is not merged yet");
    is_merged(&server, &desk, cx);
    let lags = "The project folder still has the old files";
    wait_until(cx, "the project to lag", |cx| {
        told_at(ids::CHANGES_TAKING, cx) == lags
    });
    click(ids::CHANGES_TAKE, cx);
    let came = "1 new commit in the project folder";
    wait_until(cx, "the commit to come", |cx| {
        told_at(ids::CHANGES_TAKING, cx) == came
    });
    let new = desk.repo.root.join(NEW);
    assert_eq!(fs::read_to_string(new).unwrap(), "latte 1350\n");
    assert_eq!(told(cx), "", "the chat does not say it a second time");
    closes_the_panel(&desk, cx);
    assert_eq!(told(cx), came, "without the panel the chat says it");
}

fn has_a_commit_of_its_own(desk: &Desk, file: &str, text: &str) {
    desk.repo.write(file, text);
    desk.repo.git(&["add", file]);
    desk.repo.git(&["commit", "--quiet", "-m", "Mine"]);
}

fn offered(cx: &mut VisualTestContext) -> String {
    told_at(ids::SESSION_TAKE, cx)
}

#[gpui_kit::test]
fn own_commits_are_named_as_the_reason_and_one_button_merges_them(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[]));
    let (desk, _shell, cx) = followed(cx, &server);
    works_in_a_copy(&desk, cx);
    closes_the_panel(&desk, cx);
    is_a_commit_ahead(&desk);
    has_a_commit_of_its_own(&desk, "own.txt", "mine\n");
    is_merged(&server, &desk, cx);
    let lags = "PR merged into main. The project folder still has the old files";
    wait_until(cx, "the project to lag", |cx| told(cx) == lags);
    assert_eq!(offered(cx), "Bring into the project");

    click(ids::SESSION_TAKE, cx);
    let own = "Not brought in: the project folder has 1 commit of yours";
    wait_until(cx, "the reason it did not come", |cx| told(cx) == own);
    assert_eq!(offered(cx), "Merge", "the button does what is left to do");
    let new = desk.repo.root.join(NEW);
    assert!(!new.exists(), "nothing is merged unasked");

    click(ids::SESSION_TAKE, cx);
    let came = "1 new commit in the project folder";
    wait_until(cx, "the commit to come", |cx| told(cx) == came);
    assert_eq!(fs::read_to_string(new).unwrap(), "latte 1350\n");
    let mine = fs::read_to_string(desk.repo.root.join("own.txt"));
    assert_eq!(mine.unwrap(), "mine\n", "the own commit is kept");
}

#[gpui_kit::test]
fn own_commits_that_change_the_same_place_are_not_merged_and_the_file_is_named(
    cx: &mut TestAppContext,
) {
    let server = Server::saying(pr_42(&[]));
    let (desk, _shell, cx) = followed(cx, &server);
    works_in_a_copy(&desk, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    is_a_commit_ahead(&desk);
    has_a_commit_of_its_own(&desk, NEW, "latte 1400\n");
    is_merged(&server, &desk, cx);
    let (at_the_foot, button) = (ids::CHANGES_TAKING, ids::CHANGES_TAKE);
    let lags = "The project folder still has the old files";
    wait_until(cx, "the project to lag", |cx| {
        told_at(at_the_foot, cx) == lags
    });
    click(button, cx);
    wait_until(cx, "the button to merge", |cx| {
        told_at(button, cx) == "Merge"
    });

    click(button, cx);
    let both = "Not merged: your commits and the new ones change the same place in prices.txt. \
                The folder is as it was";
    wait_until(cx, "the file that both change", |cx| {
        told_at(at_the_foot, cx) == both
    });
    let mine = fs::read_to_string(desk.repo.root.join(NEW));
    assert_eq!(mine.unwrap(), "latte 1400\n", "the folder is as it was");
    let loose = desk
        .repo
        .git(&["status", "--porcelain", "--untracked-files=no"]);
    assert_eq!(loose, "", "no merge is left half done");
    assert_eq!(told_at(button, cx), "Merge");
    assert_eq!(told(cx), "", "the chat does not say it a second time");
}

#[gpui_kit::test]
fn without_a_foot_in_changes_the_chat_keeps_the_line(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[]));
    let (desk, _shell, cx) = followed(cx, &server);
    works_in_a_copy(&desk, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    is_a_commit_ahead(&desk);
    is_merged(&server, &desk, cx);
    let lags = "The project folder still has the old files";
    wait_until(cx, "the project to lag", |cx| {
        told_at(ids::CHANGES_TAKING, cx) == lags
    });
    assert_eq!(told(cx), "", "the foot says it");

    desk.cockpit.update(cx, |cockpit, cx| {
        let known = cockpit.state().session(desk.session).unwrap();
        let mut gone = known.as_ref().clone();
        gone.project_root = desk.repo.base.join("a-copy-that-is-gone");
        gone.updated_at += chrono::Duration::milliseconds(5);
        let told = BusRecv::Event(BusEvent::Session(Arc::new(gone)));
        cockpit.receive(vec![told], cx);
    });
    frame(cx);
    let has_git = desk.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().session(desk.session).unwrap();
        cockpit.git_of(known).is_some()
    });
    assert!(!has_git, "its folder is not read");
    assert_eq!(told_at(ids::CHANGES_TAKING, cx), "", "no foot is drawn");
    let whole = "PR merged into main. The project folder still has the old files";
    assert_eq!(told(cx), whole, "so the chat says it");
}
