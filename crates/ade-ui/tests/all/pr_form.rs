use std::sync::Arc;

use ade_core::forge::{Followed, Outcome, PrStage, Repo};
use ade_forge::Lack;
use ade_ui::ids;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::forge::{BRANCH, Server, followed, pr_42};
use crate::support::settings::{click, typed};
use crate::support::{frame, wait_until};

fn without_a_pr() -> Arc<Server> {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.finds.lock().unwrap() = false;
    server
}

fn stands(cx: &mut VisualTestContext, id: &'static str) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(id).is_some())
}

fn opens_the_form(cx: &mut VisualTestContext) {
    wait_until(cx, "the button", |cx| {
        frame(cx);
        cx.update(|window, _| {
            let button = window.try_find(ids::CHANGES_OPEN_PR);
            button.is_some_and(|button| button.label() == Some("Open PR"))
        })
    });
    click(ids::CHANGES_OPEN_PR, cx);
    wait_until(cx, "the form", |cx| stands(cx, ids::PR_FORM));
}

#[gpui_kit::test]
fn a_pr_is_opened_with_my_words_and_found_at_once(cx: &mut TestAppContext) {
    let server = without_a_pr();
    let (desk, _shell, cx) = followed(cx, &server);
    opens_the_form(cx);
    assert!(server.heard("create").is_empty());
    typed(ids::PR_TITLE, " by percent", cx);
    click(ids::PR_AS_A_DRAFT, cx);
    click(ids::CHANGES_OPEN_PR, cx);
    wait_until(cx, "the PR", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            known.is_some_and(|known| known.number == Some(42))
        })
    });
    let made = server.heard("create");
    assert_eq!(made.len(), 1);
    assert!(made[0].starts_with("create draft main: ") && made[0].contains("by percent"));
    assert!(!stands(cx, ids::PR_FORM), "the form has done its work");
}

#[gpui_kit::test]
fn a_refusal_keeps_the_words(cx: &mut TestAppContext) {
    let server = without_a_pr();
    let words = "GraphQL: No commits between main and feature/splits";
    *server.does.lock().unwrap() = Err(Lack::Said(words.to_owned()));
    let (desk, _shell, cx) = followed(cx, &server);
    opens_the_form(cx);
    typed(ids::PR_TITLE, " by percent", cx);
    click(ids::CHANGES_OPEN_PR, cx);
    wait_until(cx, "the refusal", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            cockpit.why_no_pr_was_made(desk.session).is_some()
        })
    });
    assert!(stands(cx, ids::PR_FORM));
    click(ids::PR_FORM_CLOSE, cx);
    assert!(!stands(cx, ids::PR_FORM));
    *server.does.lock().unwrap() = Ok(());
    opens_the_form(cx);
    click(ids::CHANGES_OPEN_PR, cx);
    wait_until(cx, "the second try", |_| server.heard("create").len() == 2);
    let made = server.heard("create");
    assert_eq!(made[0], made[1], "nothing I wrote was lost");
}

#[gpui_kit::test]
fn a_pr_that_was_being_made_when_usta_fell_is_looked_up(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = followed(cx, &server);
    let repo = Repo::at("git@github.com:harbor/app.git").unwrap();
    let begun = Followed {
        number: None,
        stage: PrStage::Creating,
        ..Followed::found(&repo.pr(1), BRANCH)
    };
    let store = ade_core::Store::open_in_memory().unwrap();
    store.keep_pr(desk.session, &begun).unwrap();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_store(Arc::new(store), cx));
    wait_until(cx, "the PR", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            known.is_some_and(|known| known.number == Some(42))
        })
    });
    assert!(server.heard("create").is_empty(), "no second one is made");
}

#[gpui_kit::test]
fn a_fork_is_led_to_the_page_where_the_server_asks_whose_it_is(cx: &mut TestAppContext) {
    let server = without_a_pr();
    server.rules.lock().unwrap().is_fork = true;
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the button", |cx| stands(cx, ids::CHANGES_OPEN_PR));
    click(ids::CHANGES_OPEN_PR, cx);
    wait_until(cx, "the question about the page", |cx| {
        frame(cx);
        cx.update(|window, cx| window.has_active_dialog(cx))
    });
    assert!(!stands(cx, ids::PR_FORM));
    assert!(
        server.heard("create").is_empty(),
        "nothing is made in a fork"
    );
}
