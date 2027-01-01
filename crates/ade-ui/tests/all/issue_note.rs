use std::sync::Arc;

use ade_core::forge::{IssueId, IssueLink, Outcome, Repo};
use ade_core::{EventBus, SessionId, Store};
use ade_forge::Lack;
use ade_ui::{ids, toasts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::forge::{ADDRESS, Server, followed, followed_as, pr_42};
use crate::support::review::Desk;
use crate::support::settings::{click, typed};
use crate::support::{frame, wait_until};

const MENU: &str = "popup-menu";
const WRITE: &str = "Comment in the issue…";
const AGAIN: &str = "Comment again (sent at ";
const IT_IS_THERE: &str = "The comment is in issue 12";
const LOOK_FIRST: &str = "Look whether the comment is there before you send it again.";
const REFUSED: &str = "GitHub did not take the comment: issue is locked";
const ITS_TEXT: &str = "The work is in PR 42: Uneven splits\n\
     https://github.com/harbor/app/pull/42\n\n\
     All checks passed.";
const A_KEY: &str = " ghp_a1B2a1B2a1B2a1B2a1B2a1B2a1B2a1B2a1B2";

fn link() -> IssueLink {
    IssueLink {
        id: IssueId::named("#12", Repo::at(ADDRESS).as_ref()).unwrap(),
        title: "Percent field accepts 120".to_owned(),
        closed_at: None,
        told_at: None,
    }
}

fn the_menu_says(cx: &mut VisualTestContext) -> Vec<String> {
    click(ids::CHANGES_MORE, cx);
    frame(cx);
    cx.update(|window, _| {
        let menu = window.within(MENU);
        let items = (0_usize..8).map_while(|at| menu.try_find(at));
        let said = items.map(|item| item.label().unwrap_or_default().to_owned());
        said.collect()
    })
}

fn offered(cx: &mut VisualTestContext) -> Option<usize> {
    let said = the_menu_says(cx);
    said.iter().position(|item| item == WRITE)
}

fn a_toast_says(cx: &mut VisualTestContext, words: &str) -> bool {
    let shown = cx.update(|_, cx| toasts::shown(cx));
    shown.iter().any(|toast| toast.message().as_ref() == words)
}

fn wrote(desk: &Desk, cx: &mut VisualTestContext) -> bool {
    desk.cockpit.read_with(cx, |cockpit, _| {
        let went = cockpit.wrote_to_the_issue_at(desk.session).is_some();
        went && !cockpit.is_writing_to_the_issue(desk.session)
    })
}

fn the_pr_is_read(desk: &Desk, cx: &mut VisualTestContext) {
    wait_until(cx, "the PR to be read", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            known.is_some_and(|known| known.seen.is_some())
        })
    });
}

fn from_an_issue<'a>(
    cx: &'a mut TestAppContext,
    server: &Arc<Server>,
) -> (Desk, Entity<ade_ui::Shell>, &'a mut VisualTestContext) {
    let (desk, shell, cx) = followed(cx, server);
    the_pr_is_read(&desk, cx);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.links_an_issue(desk.session, link(), cx);
    });
    for _ in 0..4 {
        frame(cx);
    }
    (desk, shell, cx)
}

fn chooses(cx: &mut VisualTestContext, at: usize) {
    cx.update(|window, cx| window.within(MENU).click(at, cx));
    for _ in 0..4 {
        frame(cx);
    }
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}

fn opens_the_draft(cx: &mut VisualTestContext) {
    let at = offered(cx).expect("the menu offers a comment");
    chooses(cx, at);
}

fn opens_another_draft(cx: &mut VisualTestContext) -> String {
    let said = the_menu_says(cx);
    assert!(!said.iter().any(|item| item == WRITE), "{said:?}");
    let again = said.iter().position(|item| item.starts_with(AGAIN));
    let again = again.unwrap_or_else(|| panic!("no other comment in {said:?}"));
    chooses(cx, again);
    said[again].clone()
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
    wait_until(cx, "the comment to be sent", |cx| wrote(&desk, cx));
    frame(cx);
    let there = format!("comment 12 in github.com/harbor/app: {ITS_TEXT}");
    assert_eq!(server.heard("comment"), [there]);
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    assert!(a_toast_says(cx, IT_IS_THERE));
}

#[gpui_kit::test]
fn a_second_press_sends_no_second_comment(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = from_an_issue(cx, &server);
    opens_the_draft(cx);
    cx.update(|window, cx| {
        window.click(ids::ISSUE_NOTE_SEND, cx);
        window.click(ids::ISSUE_NOTE_SEND, cx);
    });
    cx.simulate_keystrokes("enter");
    wait_until(cx, "the comment to be sent", |cx| wrote(&desk, cx));
    frame(cx);
    assert_eq!(server.heard("comment").len(), 1);
}

#[gpui_kit::test]
fn a_draft_put_away_while_its_comment_goes_offers_no_second_and_hears_the_end(
    cx: &mut TestAppContext,
) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = from_an_issue(cx, &server);
    let sends_and_puts_away = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            toasts::clear(cx);
            window.click(ids::ISSUE_NOTE_SEND, cx);
            window.click(ids::ISSUE_NOTE_CANCEL, cx);
        });
        desk.cockpit.read_with(cx, |cockpit, _| {
            assert!(cockpit.is_writing_to_the_issue(desk.session));
            assert!(!cockpit.may_write_to_the_issue(desk.session), "one goes");
        });
        wait_until(cx, "the answer", |cx| {
            desk.cockpit.read_with(cx, |cockpit, _| {
                !cockpit.is_writing_to_the_issue(desk.session)
            })
        });
        for _ in 0..4 {
            frame(cx);
        }
        assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    };
    opens_the_draft(cx);
    *server.does.lock().unwrap() = Err(Lack::NotAllowed("issue is locked".to_owned()));
    sends_and_puts_away(cx);
    assert!(a_toast_says(cx, REFUSED));
    assert!(!wrote(&desk, cx));

    opens_the_draft(cx);
    *server.does.lock().unwrap() = Ok(());
    sends_and_puts_away(cx);
    assert!(a_toast_says(cx, IT_IS_THERE) && !a_toast_says(cx, REFUSED));
    assert!(wrote(&desk, cx));
    assert_eq!(server.heard("comment").len(), 2);
}

#[gpui_kit::test]
fn a_comment_that_did_not_go_says_why(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = from_an_issue(cx, &server);
    opens_the_draft(cx);
    let unclear = format!("GitHub gave no clear answer. {LOOK_FIRST}");
    let said = format!("{LOOK_FIRST} GitHub answered: HTTP 500");
    for (lack, why) in [
        (
            Lack::NotAllowed("issue is locked".to_owned()),
            REFUSED.to_owned(),
        ),
        (
            Lack::Offline,
            format!("No connection to GitHub. {LOOK_FIRST}"),
        ),
        (
            Lack::Limited { until: None },
            "GitHub takes no more requests for now. Send the comment later.".to_owned(),
        ),
        (Lack::Said("HTTP 500".to_owned()), said),
        (Lack::TimedOut, unclear),
    ] {
        *server.does.lock().unwrap() = Err(lack);
        click(ids::ISSUE_NOTE_SEND, cx);
        wait_until(cx, &why, |cx| told(cx) == why);
        assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    }
    assert!(!wrote(&desk, cx));
    assert!(!a_toast_says(cx, REFUSED), "the draft says it, once");
    *server.does.lock().unwrap() = Ok(());
    click(ids::ISSUE_NOTE_SEND, cx);
    wait_until(cx, "the comment to be sent", |cx| wrote(&desk, cx));
    assert_eq!(server.heard("comment").len(), 6);
}

#[gpui_kit::test]
fn after_a_restart_the_menu_says_that_a_comment_went_and_when(
    cx: &mut TestAppContext,
    later: &mut TestAppContext,
) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let looks = Store::open(&file).unwrap();
    let kept = |session: SessionId| looks.issues().unwrap().remove(&session);
    let (session, went) = {
        let (desk, _shell, cx) = followed(cx, &server);
        let store = Arc::new(Store::open(&file).unwrap());
        desk.cockpit.update(cx, |cockpit, cx| {
            cockpit.use_store(store, cx);
            cockpit.links_an_issue(desk.session, link(), cx);
        });
        the_pr_is_read(&desk, cx);
        opens_the_draft(cx);
        click(ids::ISSUE_NOTE_SEND, cx);
        wait_until(cx, "the comment to be kept", |_| {
            kept(desk.session).is_some_and(|link| link.told_at.is_some())
        });
        (desk.session, kept(desk.session).unwrap().told_at.unwrap())
    };

    let bus = EventBus::default();
    let (desk, _shell, cx) = followed_as(later, &server, &bus, session);
    let store = Arc::new(Store::open(&file).unwrap());
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    the_pr_is_read(&desk, cx);
    wait_until(cx, "the issue to be known again", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.issue_of(session).is_some())
    });
    let known = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.wrote_to_the_issue_at(session));
    assert_eq!(known, Some(went));
    let offered = opens_another_draft(cx);
    let clock = went.with_timezone(&chrono::Local).format("%H:%M");
    assert!(offered.starts_with(&format!("{AGAIN}{clock}")), "{offered}");
    assert!(offered.ends_with(")…"), "{offered}");
    let said = told(cx);
    let one_went = format!("A comment went to this issue at {clock}");
    assert!(said.starts_with(&one_went), "{said}");
    assert_eq!(server.heard("comment").len(), 1);

    click(ids::ISSUE_NOTE_SEND, cx);
    wait_until(cx, "another comment, on purpose", |_| {
        kept(session).is_some_and(|link| link.told_at > Some(went))
    });
    assert_eq!(server.heard("comment").len(), 2);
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
    the_pr_is_read(&desk, cx);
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
