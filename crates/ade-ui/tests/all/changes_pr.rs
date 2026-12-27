use ade_core::forge::{Outcome, Pr, PrState};
use ade_forge::Lack;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::forge::{Server, followed, pr_42};
use crate::support::review::{Desk, FILE};
use crate::support::settings::click;
use crate::support::{frame, wait_until};

fn line(cx: &mut VisualTestContext) -> String {
    frame(cx);
    cx.update(|window, _| {
        let line = window.try_find(ids::CHANGES_REVIEW);
        let line = line.and_then(|line| line.label().map(ToOwned::to_owned));
        line.unwrap_or_default()
    })
}

fn wait_for_the_line(cx: &mut VisualTestContext, wanted: &str) {
    wait_until(cx, wanted, |cx| line(cx) == wanted);
}

fn asks_again(desk: &Desk, cx: &mut VisualTestContext) {
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
}

#[gpui_kit::test]
fn the_foot_says_how_the_pr_of_the_branch_stands(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[
        ("test", Outcome::Failed),
        ("lint", Outcome::Passed),
    ]));
    let (desk, _shell, cx) = followed(cx, &server);
    wait_for_the_line(cx, "PR 42: test failed");
    cx.update(|window, _| {
        let step = window.find(ids::CHANGES_PR);
        assert_eq!(step.label(), Some("See what failed"));
        assert!(window.try_find(ids::CHANGES_PR_OVER).is_none());
        assert!(window.try_find(ids::PR_OPENS_THERE).is_some());
        assert_eq!(window.find(ids::PR_PAGE).label(), Some("GitHub"));
    });
    let asked = server.asked.lock().unwrap().clone();
    assert_eq!(asked[..2], ["find feature/splits", "read"]);

    server.says(Ok(pr_42(&[("test", Outcome::Passed)])));
    asks_again(&desk, cx);
    wait_for_the_line(cx, "PR 42, all checks passed");
    cx.update(|window, _| {
        let step = window.find(ids::CHANGES_PR);
        assert_eq!(step.label(), Some("Merge"));
        assert_ne!(step.disabled(), Some(true));
    });

    server.says(Err(Lack::Offline));
    asks_again(&desk, cx);
    wait_until(cx, "the reason to stand under the line", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::CHANGES_PR_UNDER).is_some())
    });
    assert_eq!(line(cx), "PR 42, all checks passed");
    cx.update(|window, _| {
        assert_eq!(window.find(ids::CHANGES_PR).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn an_edit_comes_before_the_pr_and_the_pr_stays_in_sight(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    let (desk, _shell, cx) = followed(cx, &server);
    wait_for_the_line(cx, "PR 42: test failed");
    desk.write(cx, FILE, "a fix\n", 1);
    wait_for_the_line(cx, "Ready to commit");
    cx.update(|window, _| {
        assert!(window.find(ids::CHANGES_PR_OVER).visible());
        assert!(window.find(ids::CHANGES_COMMIT).visible());
        assert!(window.try_find(ids::CHANGES_PR).is_none());
    });
}

#[gpui_kit::test]
fn a_merged_pr_offers_to_end_the_session(cx: &mut TestAppContext) {
    let head = "1a2b3c4d5e6f".to_owned();
    let server = Server::saying(Pr {
        state: PrState::Merged,
        head,
        ..pr_42(&[])
    });
    let (desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the PR to be read", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            known.is_some_and(|known| known.seen.is_some())
        })
    });
    let other_work = line(cx);
    assert!(!other_work.contains("PR 42"), "it is about other commits");

    server.says(Ok(Pr {
        state: PrState::Merged,
        head: desk.repo.git(&["rev-parse", "HEAD"]),
        ..pr_42(&[])
    }));
    asks_again(&desk, cx);
    wait_for_the_line(cx, "PR 42 merged");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the session to be put away", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.known_session(desk.session);
            known.is_some_and(|session| session.archived)
        })
    });
}
