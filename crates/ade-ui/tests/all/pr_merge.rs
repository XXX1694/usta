use std::sync::Arc;
use std::time::Duration;

use ade_core::forge::{Gate, Merging, Outcome, Pr, PrState};
use ade_forge::Lack;
use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use crate::support::forge::{Server, followed, pr_42};
use crate::support::keys::press;
use crate::support::review::Desk;
use crate::support::settings::click;
use crate::support::{frame, wait_until};

const HEAD: &str = "1a2b3c4d5e6f";
const STEP: Duration = Duration::from_millis(50);

fn green() -> Arc<Server> {
    Server::saying(pr_42(&[("test", Outcome::Passed)]))
}

fn stands(cx: &mut VisualTestContext, id: &'static str) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(id).is_some())
}

fn label(cx: &mut VisualTestContext, id: &'static str) -> Option<String> {
    frame(cx);
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(ToString::to_string)
    })
}

fn words_in(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> String {
    frame(cx);
    let id = id.into();
    cx.update(|window, _| {
        let drawn = texts(window);
        let there = drawn.iter().filter(|text| text.path().contains(&id));
        let said: Vec<&str> = there.map(|text| text.text()).collect();
        said.join(" ")
    })
}

fn asks_to_merge(cx: &mut VisualTestContext) {
    wait_until(cx, "the button of the merge", |cx| {
        label(cx, ids::CHANGES_PR).as_deref() == Some("Merge")
    });
    click(ids::CHANGES_PR, cx);
    assert!(stands(cx, ids::PR_MERGE_ASKS), "it asks once");
}

fn has_ways(desk: &Desk, cx: &mut VisualTestContext) {
    wait_until(cx, "the rules of the repository", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let repo = cockpit.pr_of(desk.session).map(|known| known.repo.clone());
            repo.is_some_and(|repo| cockpit.way_of_merging(&repo).is_some())
        })
    });
}

#[gpui_kit::test]
fn a_green_pr_is_merged_after_one_question(cx: &mut TestAppContext) {
    let server = green();
    let (desk, _shell, cx) = followed(cx, &server);
    asks_to_merge(cx);
    has_ways(&desk, cx);
    let told = words_in(cx, ids::PR_MERGE_ASKS);
    for words in ["Merge PR 42 into main?", "3 commits", "squash"] {
        assert!(told.contains(words), "{words} in {told}");
    }
    assert_eq!(label(cx, ids::PR_WAY).as_deref(), Some("As one commit"));
    assert!(
        server.heard("merge").is_empty(),
        "nothing happens before the answer"
    );
    click(ids::PR_MERGES_NOT, cx);
    assert!(!stands(cx, ids::PR_MERGE_ASKS) && server.heard("merge").is_empty());

    asks_to_merge(cx);
    server.says(Ok(Pr {
        state: PrState::Merged,
        head: desk.repo.git(&["rev-parse", "HEAD"]),
        ..pr_42(&[("test", Outcome::Passed)])
    }));
    click(ids::PR_MERGES, cx);
    wait_until(cx, "the server to say that it is merged", |cx| {
        desk.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.pr_of(desk.session);
            let seen = known.and_then(|known| known.seen.as_ref());
            seen.is_some_and(|pr| pr.state == PrState::Merged)
        })
    });
    let is_told = |cx: &mut VisualTestContext| {
        label(cx, ids::CHANGES_REVIEW).as_deref() == Some("PR 42 merged")
    };
    assert!(!is_told(cx), "the head does not run ahead of the button");
    assert_eq!(server.heard("merge"), [format!("merge 42 Squash {HEAD}")]);
    assert!(
        !stands(cx, ids::CHANGES_SERVER_WORKS),
        "a moment needs no line"
    );
    let mut words: Vec<String> = Vec::new();
    for _ in 0..80 {
        cx.executor().advance_clock(STEP);
        cx.run_until_parked();
        let word = label(cx, ids::CHANGES_PR);
        let is_merging = word.as_deref() == Some("Merging");
        assert_eq!(is_told(cx), !is_merging, "{word:?}");
        words.extend(word);
    }
    let stood = words.iter().filter(|word| *word == "Merged").count();
    let stood = STEP * u32::try_from(stood).unwrap();
    let read = Duration::from_millis(850);
    assert!(stood.abs_diff(read) <= STEP, "Merged stood for {stood:?}");
    words.dedup();
    assert_eq!(words, ["Merging", "Merged", "End session"]);
    assert_eq!(words_in(cx, ids::CHANGES_REVIEW), "Merged into main");
}

#[gpui_kit::test]
fn a_newer_commit_stops_the_merge_and_a_second_click_meets_nothing(cx: &mut TestAppContext) {
    let server = green();
    *server.does.lock().unwrap() = Err(Lack::Moved);
    let (desk, _shell, cx) = followed(cx, &server);
    asks_to_merge(cx);
    has_ways(&desk, cx);
    click(ids::PR_MERGES, cx);
    wait_until(cx, "the refusal", |cx| {
        words_in(cx, ids::CHANGES_PR_UNDER) == "PR 42 was not merged"
    });
    assert!(!stands(cx, ids::PR_MERGE_ASKS));
    cx.update(|window, _| {
        let step = window.find(ids::CHANGES_PR);
        assert_eq!(step.disabled(), Some(true), "it rests for a second");
    });
    assert_eq!(server.heard("merge").len(), 1);
}

#[gpui_kit::test]
fn the_question_goes_when_the_commit_under_it_changes(cx: &mut TestAppContext) {
    let server = green();
    let (desk, _shell, cx) = followed(cx, &server);
    asks_to_merge(cx);
    server.says(Ok(Pr {
        head: "9f8e7d6c5b4a".to_owned(),
        ..pr_42(&[("test", Outcome::Passed)])
    }));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_until(cx, "the question to go", |cx| {
        !stands(cx, ids::PR_MERGE_ASKS)
    });
    assert!(server.heard("merge").is_empty());
}

#[gpui_kit::test]
fn only_what_the_repository_allows_is_offered(cx: &mut TestAppContext) {
    let server = green();
    server.rules.lock().unwrap().ways = vec![Merging::Rebase];
    let (desk, _shell, cx) = followed(cx, &server);
    asks_to_merge(cx);
    has_ways(&desk, cx);
    let told = words_in(cx, ids::PR_MERGE_ASKS);
    assert!(told.contains("As commits on top of main"), "{told}");
    assert!(!stands(cx, ids::PR_WAY), "there is nothing to choose");
    click(ids::PR_MERGES, cx);
    wait_until(cx, "the merge", |_| !server.heard("merge").is_empty());
    assert_eq!(server.heard("merge"), [format!("merge 42 Rebase {HEAD}")]);
}

#[gpui_kit::test]
fn whoever_may_not_merge_sees_no_button(cx: &mut TestAppContext) {
    let server = green();
    server.rules.lock().unwrap().may_merge = false;
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the line of the PR", |cx| {
        label(cx, ids::CHANGES_REVIEW).as_deref() == Some("PR 42, all checks passed")
    });
    wait_until(cx, "the button to go", |cx| !stands(cx, ids::CHANGES_PR));
}

#[gpui_kit::test]
fn a_check_that_was_not_run_is_run_again(cx: &mut TestAppContext) {
    let server = Server::saying(Pr {
        gate: Gate::Blocked,
        ..pr_42(&[("test", Outcome::NotRun), ("lint", Outcome::Passed)])
    });
    let (_desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the button", |cx| {
        label(cx, ids::CHANGES_PR).as_deref() == Some("Run again")
    });
    assert!(server.heard("log").is_empty(), "there is no log to read");
    click(ids::CHANGES_PR, cx);
    wait_until(cx, "the job to start", |_| {
        !server.heard("again").is_empty()
    });
    assert_eq!(server.heard("again"), ["again 4"]);
}

#[gpui_kit::test]
fn what_somebody_cancelled_can_be_started_again(cx: &mut TestAppContext) {
    let server = Server::saying(Pr {
        gate: Gate::OpenWithFailures,
        ..pr_42(&[("test", Outcome::Cancelled), ("build", Outcome::Cancelled)])
    });
    let (desk, _shell, cx) = followed(cx, &server);
    wait_until(cx, "the line of the PR", |cx| {
        words_in(cx, ids::CHANGES_REVIEW) == "PR 42, 0 passed, 2 cancelled"
    });
    assert!(
        !stands(cx, ids::CHANGES_PR),
        "a cancelled run proves nothing"
    );
    desk.cockpit.update(cx, |cockpit, cx| {
        assert!(cockpit.run_the_checks_again(desk.session, cx));
    });
    wait_until(cx, "the jobs to start", |_| {
        !server.heard("again").is_empty()
    });
    assert_eq!(server.heard("again"), ["again 4 5"]);
}

#[gpui_kit::test]
fn a_branch_that_could_not_be_deleted_is_told(cx: &mut TestAppContext) {
    let server = green();
    let (desk, _shell, cx) = followed(cx, &server);
    server.says(Ok(Pr {
        state: PrState::Merged,
        head: desk.repo.git(&["rev-parse", "HEAD"]),
        ..pr_42(&[("test", Outcome::Passed)])
    }));
    desk.cockpit
        .update(cx, |cockpit, _| cockpit.look_at_the_pr_again(desk.session));
    wait_until(cx, "the word that it is merged", |cx| {
        label(cx, ids::CHANGES_REVIEW).as_deref() == Some("PR 42 merged")
    });
    *server.does.lock().unwrap() = Err(Lack::Moved);
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.delete_the_branch(desk.session, cx)
    });
    wait_until(cx, "the reason", |cx| {
        words_in(cx, ids::CHANGES_PR_UNDER)
            == "The branch was not deleted: there are newer commits on it"
    });
}

#[gpui_kit::test]
fn enter_before_the_rules_are_known_leaves_the_question_where_it_is(cx: &mut TestAppContext) {
    let server = green();
    *server.is_silent.lock().unwrap() = true;
    let (_desk, _shell, cx) = followed(cx, &server);
    asks_to_merge(cx);
    press(cx, "enter");
    assert!(
        stands(cx, ids::PR_MERGE_ASKS),
        "the question is still there"
    );
    assert!(server.heard("merge").is_empty());
    press(cx, "escape");
    assert!(!stands(cx, ids::PR_MERGE_ASKS));
}

#[gpui_kit::test]
fn a_server_that_takes_its_time_is_named_over_the_button(cx: &mut TestAppContext) {
    let server = green();
    let (desk, _shell, cx) = followed(cx, &server);
    asks_to_merge(cx);
    has_ways(&desk, cx);
    click(ids::PR_MERGES, cx);
    assert!(!stands(cx, ids::CHANGES_SERVER_WORKS));
    for _ in 0..70 {
        cx.executor().advance_clock(STEP);
        cx.run_until_parked();
    }
    assert_eq!(label(cx, ids::CHANGES_PR).as_deref(), Some("Merging"));
    let told = label(cx, ids::CHANGES_SERVER_WORKS);
    assert_eq!(told.as_deref(), Some("GitHub is still merging PR 42"));
}
