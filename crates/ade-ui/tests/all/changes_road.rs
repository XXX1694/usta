use std::time::Duration;

use ade_core::AgentStatus;
use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, TestAppContext, VisualTestContext, px};

use crate::support::agent::status;
use crate::support::forge::{a_chat_in, stands_on_a_sent_branch};
use crate::support::history::history;
use crate::support::pointer::bounds;
use crate::support::repo::lines;
use crate::support::review::{Desk, FILE, desk};
use crate::support::settings::{click, typed};
use crate::support::wakeups::{UNTIL_IT_STANDS, let_the_toolkit_rest, live_for, live_until, pass};
use crate::support::{frame, open, wait_until};

const ANSWERED: Duration = Duration::from_millis(520);
const GONE: Duration = Duration::from_millis(400);
const HALF_WAY: Duration = Duration::from_millis(120);
const UNDER_THE_FOOT: Pixels = px(20.);

fn label(cx: &mut VisualTestContext, id: &'static str) -> Option<String> {
    frame(cx);
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(ToString::to_string)
    })
}

fn is_drawn(cx: &mut VisualTestContext, words: &str) -> bool {
    cx.update(|window, _| texts(window).iter().any(|text| text.text() == words))
}

fn comes_to_be_drawn(cx: &mut VisualTestContext, words: &str) {
    live_until(cx, words, |cx| {
        let drawn = cx.update(|window, _| {
            let drawn = texts(window).into_iter();
            drawn.map(|text| text.text().to_owned()).collect::<Vec<_>>()
        });
        let is_there = drawn.iter().any(|text| text == words);
        (!is_there).then(|| format!("drawn is {drawn:?}"))
    });
}

fn commits(desk: &Desk, cx: &mut VisualTestContext) {
    desk.edit(cx);
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    desk.wait_for(cx, "the commit", |view| view.files.is_empty());
}

#[gpui_kit::test]
fn after_a_commit_stands_what_was_made_and_the_next_step(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    stands_on_a_sent_branch(&desk);
    desk.wait_for(cx, "the branch", |view| {
        view.snapshot.upstream.is_some() && view.repo.is_some()
    });
    desk.edit(cx);
    assert_eq!(
        label(cx, ids::CHANGES_ROAD).as_deref(),
        Some("Step 1 of 4: Commit")
    );
    assert_eq!(
        label(cx, ids::CHANGES_REVIEW).as_deref(),
        Some("Ready to commit")
    );
    commits(&desk, cx);
    live_for(ANSWERED + GONE, cx);
    assert_eq!(
        label(cx, ids::CHANGES_ROAD).as_deref(),
        Some("Step 2 of 4: Push")
    );
    assert_eq!(
        label(cx, ids::CHANGES_REVIEW).as_deref(),
        Some("1 commit to push")
    );
    for words in ["Committed", "Reword the notes", "1 file"] {
        assert!(is_drawn(cx, words), "{words}");
    }
    live_for(Duration::from_secs(2), cx);
    assert_eq!(
        label(cx, ids::CHANGES_OPEN_PR).as_deref(),
        Some("Push to GitHub")
    );
    crate::support::history::show_commits(&shell, cx);
    wait_until(cx, "the tree of commits to show it too", |cx| {
        let top = history(&shell, cx).and_then(|tree| Some(tree.commit(0)?.subject.clone()));
        top.as_deref() == Some("Reword the notes")
    });
    pass(UNTIL_IT_STANDS, cx);
    let_the_toolkit_rest(cx);
    assert_eq!(pass(30, cx), 0, "it rests");
}

#[gpui_kit::test]
fn the_diff_stands_until_the_button_answers_and_then_goes_down_into_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    commits(&desk, cx);
    frame(cx);
    let of_the_list = |cx: &mut VisualTestContext| bounds(cx, ids::changed_file(FILE)).is_some();
    let top = |cx: &mut VisualTestContext| -> Option<Pixels> {
        frame(cx);
        bounds(cx, ids::leaving_file(FILE)).map(|file| file.top())
    };
    assert!(of_the_list(cx), "it says Committing");
    assert_eq!(top(cx), None);
    live_for(ANSWERED, cx);
    let begins = top(cx).expect("the file is on its way");
    live_for(HALF_WAY, cx);
    assert!(!of_the_list(cx));
    let later = top(cx).expect("it is still seen");
    assert!(later > begins, "{begins:?} and {later:?}");
    live_for(GONE, cx);
    assert_eq!(top(cx), None);
    assert!(is_drawn(cx, "Committed"));
}

#[gpui_kit::test]
fn with_reduce_motion_the_commit_is_simply_there(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let desk = desk(&shell, cx);
    commits(&desk, cx);
    frame(cx);
    assert!(bounds(cx, ids::leaving_file(FILE)).is_none());
    assert!(bounds(cx, ids::changed_file(FILE)).is_none());
    assert!(bounds(cx, ids::CHANGES_MADE).is_some());
}

#[gpui_kit::test]
fn the_road_opens_over_the_files_when_the_agent_is_done(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let session = a_chat_in(&desk, cx);
    status(&shell, session, AgentStatus::Working, cx);
    desk.edit(cx);
    let top = |cx: &mut VisualTestContext| {
        frame(cx);
        bounds(cx, ids::changed_file_name(FILE)).unwrap().top()
    };
    live_for(Duration::from_millis(500), cx);
    let working = top(cx);
    status(&shell, session, AgentStatus::ReadyForReview, cx);
    live_for(HALF_WAY, cx);
    let half = top(cx);
    live_for(Duration::from_millis(500), cx);
    let whole = top(cx);
    assert!(
        working < half && half < whole,
        "{working:?} {half:?} {whole:?}"
    );
    assert_eq!(
        label(cx, ids::CHANGES_REVIEW).as_deref(),
        Some("Ready to commit")
    );
}

#[gpui_kit::test]
fn the_list_glides_to_a_file_that_is_near(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let path = |at: usize| format!("src/part_{at}.txt");
    for at in 0..5 {
        desk.repo.write(&path(at), &lines(12));
    }
    desk.wait_for(cx, "all files", |view| view.files.len() == 5);
    live_for(GONE, cx);
    let way = |cx: &mut VisualTestContext| {
        frame(cx);
        let page = bounds(cx, ids::CHANGES_SCROLL).unwrap();
        bounds(cx, ids::changed_file(&path(1))).unwrap().top() - page.top()
    };
    let begins = way(cx);
    click(ids::index_file(&path(1)), cx);
    live_for(Duration::from_millis(60), cx);
    let half = way(cx);
    assert!(px(1.) < half && half < begins, "{begins:?} and {half:?}");
    live_for(Duration::from_millis(500), cx);
    assert!(way(cx).abs() < px(2.));
}

#[gpui_kit::test]
fn while_the_agent_works_the_foot_is_one_line_until_somebody_writes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let session = a_chat_in(&desk, cx);
    status(&shell, session, AgentStatus::Working, cx);
    desk.edit(cx);
    live_for(GONE, cx);
    assert!(bounds(cx, ids::CHANGES_COMMIT).is_none());
    frame(cx);
    let field = bounds(cx, ids::CHANGES_MESSAGE).unwrap();
    let panel = bounds(cx, ids::PANEL_BODY).unwrap();
    assert!(
        panel.bottom() - field.bottom() >= UNDER_THE_FOOT,
        "{field:?} sticks to the foot of {panel:?}"
    );
    typed(ids::CHANGES_MESSAGE, "Reword the notes", cx);
    live_for(GONE, cx);
    assert!(bounds(cx, ids::CHANGES_COMMIT).is_some());
}

#[gpui_kit::test]
fn a_commit_of_another_session_is_not_called_ones_own(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    commits(&desk, cx);
    comes_to_be_drawn(cx, "Committed");
    let other = desk.start_another(cx);
    desk.open(other, cx);
    live_for(ANSWERED + GONE, cx);
    assert!(!is_drawn(cx, "Committed"), "it has done nothing yet");
    desk.open(desk.session, cx);
    comes_to_be_drawn(cx, "Committed");
}

#[gpui_kit::test]
fn three_leaving_files_stay_at_their_own_headers_without_overlapping(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let paths = ["src/a.txt", "src/b.txt", "src/c.txt"];
    for path in paths {
        desk.repo.write(path, &lines(4));
    }
    desk.wait_for(cx, "three files", |view| view.files.len() == 3);
    live_for(GONE, cx);
    let before: Vec<_> = paths
        .iter()
        .map(|path| bounds(cx, ids::changed_file_name(path)).unwrap())
        .collect();
    typed(ids::CHANGES_MESSAGE, "Three files", cx);
    click(ids::CHANGES_COMMIT, cx);
    desk.wait_for_git(cx);
    desk.wait_for(cx, "the commit", |view| view.files.is_empty());
    frame(cx);
    live_for(ANSWERED, cx);
    frame(cx);
    let leaving: Vec<_> = paths
        .iter()
        .map(|path| bounds(cx, ids::leaving_file(path)).unwrap())
        .collect();
    for at in 0..leaving.len() {
        assert!(
            (leaving[at].top() - before[at].top()).abs() <= px(2.),
            "{}: {:?} vs {:?}",
            paths[at],
            leaving[at],
            before[at]
        );
    }
    for pair in leaving.windows(2) {
        assert!(pair[0].bottom() <= pair[1].top(), "{pair:?}");
    }
}
