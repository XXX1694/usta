use std::time::Duration;

use ade_core::forge::{Outcome, Pr, PrStage, PrState};
use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::support::forge::{Server, followed, pr_42};
use crate::support::settings::click;
use crate::support::{frame, wait_until};

const LOG: &str = "test\tflutter test\t2026-12-24T17:42:40.1Z Expected: 34\n\
test\tflutter test\t2026-12-24T17:42:41.1Z   Actual: 33\n\
test\tflutter test\t2026-12-24T17:42:42.1Z ##[error]Some tests failed.\n";

fn waits_for_the_step(cx: &mut VisualTestContext, wanted: &str) {
    wait_until(cx, wanted, |cx| {
        cx.executor().advance_clock(Duration::from_millis(50));
        frame(cx);
        cx.update(|window, _| {
            let step = window.try_find(ids::CHANGES_PR);
            step.is_some_and(|step| step.label() == Some(wanted) && step.disabled() != Some(true))
        })
    });
}

#[gpui_kit::test]
fn from_a_red_check_to_a_merged_pr_and_a_session_put_away(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Failed)]));
    *server.log.lock().unwrap() = LOG.as_bytes().to_vec();
    let (desk, shell, cx) = followed(cx, &server);
    let home = tempfile::tempdir().unwrap();
    let place = home.path().to_owned();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_home(place, cx));

    waits_for_the_step(cx, "Ask Claude to fix");
    click(ids::CHANGES_PR, cx);
    let given = |cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| {
            shell.session().read(cx).attached(desk.session)
        })
    };
    wait_until(cx, "the log to lie in the field", |cx| {
        !given(cx).is_empty()
    });
    let log = std::fs::read_to_string(&given(cx)[0]).unwrap();
    assert!(log.contains("Actual: 33"), "{log}");

    desk.repo.write("src/splits.txt", "by percent, whole\n");
    desk.repo
        .git(&["commit", "--quiet", "-am", "The last cent"]);
    let fixed = desk.repo.git(&["rev-parse", "HEAD"]);
    let there = "refs/remotes/origin/feature/splits";
    desk.repo.git(&["update-ref", there, "HEAD"]);
    let green = Pr {
        head: fixed.clone(),
        ..pr_42(&[("test", Outcome::Passed)])
    };
    server.says(Ok(green.clone()));
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.refresh_git(&desk.repo.root, cx);
        cockpit.look_at_the_pr_again(desk.session);
    });
    waits_for_the_step(cx, "Merge");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the ways of the repository", |cx| {
        frame(cx);
        cx.update(|window, _| {
            let merges = window.try_find(ids::PR_MERGES);
            merges.is_some_and(|merges| merges.disabled() != Some(true))
        })
    });
    server.says(Ok(Pr {
        state: PrState::Merged,
        ..green
    }));
    click(ids::PR_MERGES, cx);
    waits_for_the_step(cx, "End session");
    assert_eq!(server.heard("merge"), [format!("merge 42 Squash {fixed}")]);

    desk.repo.write("notes.txt", "not committed yet\n");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the session to be put away", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.known_session(desk.session);
            known.is_some_and(|session| session.archived)
        })
    });
    let kept = std::fs::read_to_string(desk.repo.root.join("notes.txt")).unwrap();
    assert_eq!(kept, "not committed yet\n");
    assert_eq!(desk.repo.git(&["rev-parse", "HEAD"]), fixed);
}

#[gpui_kit::test]
fn an_ended_session_with_a_merged_pr_asks_for_no_other(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let (desk, _shell, cx) = followed(cx, &server);
    let here = desk.repo.git(&["rev-parse", "HEAD"]);
    server.says(Ok(Pr {
        state: PrState::Merged,
        head: here,
        ..pr_42(&[("test", Outcome::Passed)])
    }));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    waits_for_the_step(cx, "End session");
    let file = desk.repo.root.join("src/splits.txt");
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_in_code(file, false, cx));
    wait_until(cx, "the file in front", |cx| {
        frame(cx);
        let view = desk.cockpit.read_with(cx, |cockpit, _| cockpit.view());
        view == CenterView::Code
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    waits_for_the_step(cx, "End session");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "Home", |cx| {
        let view = desk.cockpit.read_with(cx, |cockpit, _| cockpit.view());
        view == CenterView::Home
    });
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.open_session(desk.session, cx));
    for _ in 0..5 {
        frame(cx);
    }
    let is_merged = desk.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.pr_of(desk.session);
        known.is_some_and(|known| known.stage == PrStage::Merged)
    });
    assert!(is_merged, "what came of it is remembered");
    cx.update(|window, _| assert!(window.try_find(ids::CHANGES_OPEN_PR).is_none()));
}
