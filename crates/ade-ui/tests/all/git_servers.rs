use std::time::Duration;

use ade_ui::cockpit::GitAction;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::repo::{commit_all, git, write};
use crate::support::review::Desk;
use crate::support::server::{a_colleague_pushes, origin, push, shared, started, tips};
use crate::support::settings::{click, typed};
use crate::support::{frame, later, wait_until};

fn acts(desk: &Desk, action: GitAction, cx: &mut VisualTestContext) {
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.git_act(desk.session, action, cx));
    desk.wait_for_git(cx);
}

#[gpui_kit::test]
fn a_project_without_a_server_gets_one_where_push_is(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    let origin = origin(&desk);

    click(ids::CHANGES_OPEN_PR, cx);
    let whole = origin.to_str().unwrap();
    let beginning = whole.strip_suffix("in.git").unwrap();
    typed(ids::QUESTION_NAME, beginning, cx);
    click(ids::QUESTION_ANSWER, cx);
    desk.wait_for_git(cx);
    assert_eq!(desk.said(cx), "There is no repository at this address");
    assert_eq!(
        desk.repo.git(&["remote"]),
        "",
        "a wrong address is not kept"
    );

    click(ids::fault_main(ids::GIT), cx);
    cx.simulate_keystrokes("end");
    cx.update(|window, cx| window.input("in.git", cx));
    click(ids::QUESTION_ANSWER, cx);
    desk.wait_for_git(cx);
    assert_eq!(desk.note(cx), Some(("Pushed".to_owned(), false)));
    let (mine, there) = tips(&desk);
    assert_eq!(mine, there);
    desk.wait_for(cx, "the push to be seen", |view| {
        view.remote && view.snapshot.upstream.is_some()
    });
    wait_until(cx, "the button to have said its word and to go", |cx| {
        later(cx);
        frame(cx);
        cx.update(|window, _| window.try_find(ids::CHANGES_OPEN_PR).is_none())
    });
}

#[gpui_kit::test]
fn a_host_with_a_typing_mistake_is_not_kept_either(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    let wrong = "https://gihub.invalid/dev/shop.git";
    acts(&desk, GitAction::SetServer(wrong.to_owned()), cx);
    assert_eq!(desk.said(cx), "There is no way to this address");
    assert_eq!(desk.repo.git(&["remote"]), "");

    let origin = shared(&desk);
    acts(&desk, GitAction::SetServer(wrong.to_owned()), cx);
    assert_eq!(desk.said(cx), "There is no way to this address");
    assert_eq!(
        desk.repo.git(&["remote", "get-url", "origin"]),
        origin.to_str().unwrap(),
        "the address that worked is back"
    );
}

#[gpui_kit::test]
fn a_repository_made_with_a_readme_is_joined_in_one_press(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    let origin = origin(&desk);
    let website = desk.repo.base.join("website");
    git(
        &desk.repo.base,
        &[
            "clone",
            "--quiet",
            origin.to_str().unwrap(),
            website.to_str().unwrap(),
        ],
    );
    write(&website, "LICENSE", "MIT\n");
    commit_all(&website, "Initial commit");
    git(&website, &["push", "--quiet", "origin", "HEAD:main"]);

    let address = origin.to_str().unwrap().to_owned();
    acts(&desk, GitAction::SetServer(address), cx);
    assert_eq!(desk.said(cx), "The server has commits you do not have");
    click(ids::fault_main(ids::GIT), cx);
    desk.wait_for_git(cx);
    assert_eq!(desk.said(cx), "The server has a first commit of its own");
    assert!(desk.details(cx).contains("LICENSE"));

    click(ids::fault_main(ids::GIT), cx);
    desk.wait_for_git(cx);
    assert_eq!(desk.note(cx), Some(("Pushed".to_owned(), false)));
    let (mine, there) = tips(&desk);
    assert_eq!(mine, there);
    assert_eq!(desk.repo.read("LICENSE"), "MIT\n");
}

#[gpui_kit::test]
fn a_note_goes_when_somebody_else_repairs_its_cause(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    shared(&desk);
    a_colleague_pushes(&desk, "theirs.txt", "theirs\n");
    desk.repo.write("mine.txt", "mine\n");
    desk.repo.commit_all("mine");
    push(&desk, cx);
    assert_eq!(desk.said(cx), "The server has commits you do not have");
    desk.repo.write("other.txt", "an edit is not a repair\n");
    desk.wait_for(cx, "the edit to be seen", |view| view.files.len() == 1);
    assert_eq!(desk.said(cx), "The server has commits you do not have");

    desk.repo
        .git(&["pull", "--quiet", "--no-rebase", "origin", "main"]);
    wait_until(cx, "the note to go", |cx| desk.note(cx).is_none());
}

#[gpui_kit::test]
fn a_note_goes_when_the_merge_it_offers_has_begun(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    shared(&desk);
    a_colleague_pushes(&desk, "theirs.txt", "theirs\n");
    desk.repo.write("mine.txt", "mine\n");
    desk.repo.commit_all("mine");
    push(&desk, cx);
    assert_eq!(desk.said(cx), "The server has commits you do not have");
    desk.repo.git(&["fetch", "--quiet", "origin"]);
    desk.repo
        .git(&["merge", "--no-commit", "--quiet", "origin/main"]);
    wait_until(cx, "the note to go", |cx| desk.note(cx).is_none());
}

#[gpui_kit::test]
fn a_lock_that_is_gone_takes_its_note_along(cx: &mut TestAppContext) {
    let (desk, _shell, cx) = started(cx);
    let lock = desk.repo.root.join(".git/index.lock");
    desk.repo.write("mine.txt", "mine\n");
    std::fs::write(&lock, "").unwrap();
    acts(&desk, GitAction::Commit("Mine".to_owned()), cx);
    assert_eq!(desk.said(cx), "Something else works with git here");
    let later = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(6));
        frame(cx);
    };
    later(cx);
    assert_eq!(desk.said(cx), "Something else works with git here");

    std::fs::remove_file(&lock).unwrap();
    wait_until(cx, "the note to go", |cx| {
        later(cx);
        desk.note(cx).is_none()
    });
}
