use ade_core::forge::Outcome;
use ade_forge::Lack;
use ade_ui::ids;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use crate::support::forge::{Server, followed, pr_42};
use crate::support::settings::click;
use crate::support::{frame, wait_until};

fn label(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Option<String> {
    let id = id.into();
    frame(cx);
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(ToString::to_string)
    })
}

#[gpui_kit::test]
fn whoever_is_not_signed_in_is_led_in_and_then_the_pr_opens(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.finds.lock().unwrap() = false;
    *server.shut.lock().unwrap() = Some(Lack::NoSignIn);
    let (desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the way in", |cx| {
        label(cx, ids::CHANGES_ENTER).as_deref() == Some("Sign in to GitHub")
    });
    assert_eq!(
        label(cx, ids::CHANGES_PR_UNDER).as_deref(),
        Some("To open a PR from here, sign in to GitHub")
    );
    assert_eq!(label(cx, ids::CHANGES_OPEN_PR), None, "one way, not two");
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));

    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    let row = label(cx, ids::connection("GitHub"));
    assert_eq!(row.as_deref(), Some("GitHub, Sign in needed"));

    *server.shut.lock().unwrap() = None;
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.open_session(desk.session, cx);
        cockpit.comes_back(cx);
    });
    wait_until(cx, "the step to come back", |cx| {
        label(cx, ids::CHANGES_OPEN_PR).as_deref() == Some("Open PR")
    });
}

#[gpui_kit::test]
fn a_mac_without_gh_says_what_to_get(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.shut.lock().unwrap() = Some(Lack::NoProgram);
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the way in", |cx| {
        label(cx, ids::CHANGES_ENTER).as_deref() == Some("Get gh")
    });
    assert_eq!(
        label(cx, ids::CHANGES_PR_UNDER).as_deref(),
        Some("To open a PR from here, Usta needs gh")
    );
}

#[gpui_kit::test]
fn a_sign_in_lost_while_a_pr_is_written_keeps_its_words(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.finds.lock().unwrap() = false;
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the step", |cx| {
        label(cx, ids::CHANGES_OPEN_PR).as_deref() == Some("Open PR")
    });
    let is_written = |cx: &mut VisualTestContext| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::PR_FORM).is_some())
    };
    click(ids::CHANGES_OPEN_PR, cx);
    wait_until(cx, "the form", is_written);
    *server.shut.lock().unwrap() = Some(Lack::SignInExpired);
    click(ids::CHANGES_OPEN_PR, cx);
    wait_until(cx, "the way in", |cx| {
        label(cx, ids::CHANGES_ENTER).as_deref() == Some("Sign in to GitHub")
    });
    assert!(is_written(cx), "nothing that was written is lost");
    assert!(server.heard("create").is_empty());
}

#[gpui_kit::test]
fn a_gitlab_of_somebodys_own_is_named_and_does_not_pass_for_the_usual_one(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.finds.lock().unwrap() = false;
    *server.shut.lock().unwrap() = Some(Lack::NoSignIn);
    let (desk, _shell, cx) = followed(cx, &server);
    let own = "git@gitlab.example.com:harbor/app.git";
    desk.repo.git(&["remote", "set-url", "origin", own]);
    let root = desk.repo.root.clone();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_git(&root, cx));
    wait_until(cx, "the name of the server", |cx| {
        label(cx, ids::CHANGES_ENTER).as_deref() == Some("Sign in to gitlab.example.com")
    });
    assert_eq!(
        label(cx, ids::CHANGES_PR_UNDER).as_deref(),
        Some("To open a PR from here, sign in to gitlab.example.com")
    );
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_settings(cx));
    let row = label(cx, ids::connection("GitLab"));
    assert_eq!(row.as_deref(), Some("GitLab, not checked"));
}
