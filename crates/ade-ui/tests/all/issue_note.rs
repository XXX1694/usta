use std::sync::Arc;

use ade_core::forge::{IssueId, IssueLink, Outcome, Repo};
use ade_forge::Lack;
use ade_ui::ids;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::forge::{ADDRESS, Server, followed, pr_42};
use crate::support::review::Desk;
use crate::support::settings::{click, typed};
use crate::support::{frame, wait_until};

const MENU: &str = "popup-menu";
const WRITE: &str = "Comment in the issue…";
const ITS_TEXT: &str = "The work is in PR 42: Uneven splits\n\
     https://github.com/harbor/app/pull/42\n\n\
     All checks passed.";
const A_KEY: &str = " ghp_a1B2a1B2a1B2a1B2a1B2a1B2a1B2a1B2a1B2";

fn link() -> IssueLink {
    IssueLink {
        id: IssueId::named("#12", Repo::at(ADDRESS).as_ref()).unwrap(),
        title: "Percent field accepts 120".to_owned(),
        closed_at: None,
    }
}

fn offered(cx: &mut VisualTestContext) -> Option<usize> {
    click(ids::CHANGES_MORE, cx);
    frame(cx);
    cx.update(|window, _| {
        let menu = window.within(MENU);
        (0_usize..8).find(|at| {
            let item = menu.try_find(*at);
            item.is_some_and(|item| item.label() == Some(WRITE))
        })
    })
}

fn from_an_issue<'a>(
    cx: &'a mut TestAppContext,
    server: &Arc<Server>,
) -> (Desk, Entity<ade_ui::Shell>, &'a mut VisualTestContext) {
    let (desk, shell, cx) = followed(cx, server);
    wait_until(cx, "the PR to be read", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            known.is_some_and(|known| known.seen.is_some())
        })
    });
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.links_an_issue(desk.session, link(), cx);
    });
    for _ in 0..4 {
        frame(cx);
    }
    (desk, shell, cx)
}

fn opens_the_draft(cx: &mut VisualTestContext) {
    let at = offered(cx).expect("the menu offers a comment");
    cx.update(|window, cx| window.within(MENU).click(at, cx));
    for _ in 0..4 {
        frame(cx);
    }
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}

fn told(cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| {
        let told = window.try_find(ids::ISSUE_NOTE_TOLD);
        let told = told.and_then(|told| told.label().map(ToOwned::to_owned));
        told.unwrap_or_default()
    })
}

#[gpui_kit::test]
fn a_comment_goes_to_the_issue_once_and_only_after_the_button(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = from_an_issue(cx, &server);
    opens_the_draft(cx);
    assert_eq!(server.heard("comment"), Vec::<String>::new());

    click(ids::ISSUE_NOTE_SEND, cx);
    wait_until(cx, "the comment to be sent", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            !cockpit.may_write_to_the_issue(desk.session)
        })
    });
    frame(cx);
    assert_eq!(server.heard("comment"), [format!("comment 12: {ITS_TEXT}")]);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn a_draft_that_is_closed_sends_nothing(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (_desk, _shell, cx) = from_an_issue(cx, &server);
    opens_the_draft(cx);
    click(ids::ISSUE_NOTE_CANCEL, cx);
    assert_eq!(server.heard("comment"), Vec::<String>::new());
    opens_the_draft(cx);
    click(ids::ISSUE_NOTE_COPY, cx);
    let copied = cx.update(|_, cx| cx.read_from_clipboard()?.text());
    assert_eq!(copied.as_deref(), Some(ITS_TEXT));
    assert_eq!(server.heard("comment"), Vec::<String>::new());
}

#[gpui_kit::test]
fn without_a_sign_in_the_text_can_only_be_copied(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (_desk, _shell, cx) = from_an_issue(cx, &server);
    *server.does.lock().unwrap() = Err(Lack::NoSignIn);
    opens_the_draft(cx);
    click(ids::ISSUE_NOTE_SEND, cx);
    wait_until(cx, "the reason", |cx| told(cx).starts_with("Not signed in"));
    cx.update(|window, _| {
        assert!(window.try_find(ids::ISSUE_NOTE_SEND).is_none());
        assert!(window.find(ids::ISSUE_NOTE_COPY).visible());
    });
}

#[gpui_kit::test]
fn a_session_without_an_issue_is_offered_no_comment(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the PR to be read", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            known.is_some_and(|known| known.seen.is_some())
        })
    });
    let may = desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit.may_write_to_the_issue(desk.session)
    });
    assert!(!may);
}

#[gpui_kit::test]
fn enter_in_the_draft_sends_nothing(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (_desk, _shell, cx) = from_an_issue(cx, &server);
    opens_the_draft(cx);
    for keys in ["enter", "cmd-enter", "tab", "enter"] {
        cx.simulate_keystrokes(keys);
        for _ in 0..4 {
            frame(cx);
        }
    }
    assert_eq!(server.heard("comment"), Vec::<String>::new());
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn a_draft_opened_without_a_sign_in_offers_only_the_copy(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = from_an_issue(cx, &server);
    server.says(Err(Lack::NoSignIn));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_until(cx, "the missing sign-in to be known", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            known.is_some_and(|known| known.lack.is_some())
        })
    });
    opens_the_draft(cx);
    assert!(
        told(cx).starts_with("Not signed in to GitHub."),
        "{}",
        told(cx)
    );
    cx.update(|window, _| {
        assert!(window.try_find(ids::ISSUE_NOTE_SEND).is_none());
        assert!(window.find(ids::ISSUE_NOTE_COPY).visible());
    });
    click(ids::ISSUE_NOTE_COPY, cx);
    let copied = cx.update(|_, cx| cx.read_from_clipboard()?.text());
    assert_eq!(copied.as_deref(), Some(ITS_TEXT));
    assert_eq!(server.heard("comment"), Vec::<String>::new());
}

#[gpui_kit::test]
fn a_comment_with_a_key_in_it_is_not_sent(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (_desk, _shell, cx) = from_an_issue(cx, &server);
    opens_the_draft(cx);
    typed(ids::ISSUE_NOTE, A_KEY, cx);
    click(ids::ISSUE_NOTE_SEND, cx);
    wait_until(cx, "the reason", |cx| {
        told(cx).starts_with("This looks like a key")
    });
    assert_eq!(server.heard("comment"), Vec::<String>::new());
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}
