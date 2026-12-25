use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project, TaskSession};
use ade_ui::cockpit::CenterView;
use ade_ui::command_palette::{Section, Sought, found, sections};
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::keys::{bind, has_focus, press};
use crate::support::repo::commit_all;
use crate::support::review::{Desk, desk};
use crate::support::settings::click;
use crate::support::{cockpit, feed, frame, open, project, session, world, yard};

fn labels(section: &Section) -> Vec<String> {
    let rows = section.rows.iter();
    rows.map(|row| row.label.to_string()).collect()
}

fn typed(shell: &Entity<Shell>, words: &str, cx: &mut VisualTestContext) -> Vec<Section> {
    cockpit(shell, cx).read_with(cx, |cockpit, cx| {
        found(&sections(cockpit, cx), &[], &Sought::new(words))
    })
}

fn first(shell: &Entity<Shell>, words: &str, cx: &mut VisualTestContext) -> String {
    let found = typed(shell, words, cx);
    let first = found.first().map(labels).unwrap_or_default();
    first.first().cloned().unwrap_or_default()
}

fn offered(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<String> {
    let all = typed(shell, "", cx);
    let commands = all.last().map(labels).unwrap_or_default();
    let steps = ["Commit", "Push", "Open PR", "Merge", "End session"];
    let is_a_step = |label: &String| steps.contains(&label.as_str());
    commands.into_iter().filter(is_a_step).collect()
}

fn with_sessions(cx: &mut VisualTestContext, shell: &Entity<Shell>, titles: &[&str]) {
    let harbor: Project = project("harbor_app");
    let sessions = titles
        .iter()
        .map(|title| session(&harbor, title, AgentStatus::Idle));
    let sessions: Vec<TaskSession> = sessions.collect();
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    let told = sessions.into_iter().map(Arc::new).map(BusEvent::Session);
    events.extend(told);
    feed(shell, cx, events);
}

#[gpui_kit::test]
fn what_begins_a_name_comes_before_a_word_that_only_belongs_to_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    with_sessions(cx, &shell, &["Fix the comments", "Telecommuting page"]);

    let found = typed(&shell, "comm", cx);
    let titles: Vec<&str> = found.iter().map(|section| section.title).collect();
    assert_eq!(titles, ["Commands", "Sessions"]);
    let commands = labels(&found[0]);
    assert_eq!(commands[0], "Commits");
    let changes = commands.iter().position(|label| label == "Changes");
    assert_eq!(changes, Some(commands.len() - 1), "a synonym comes last");
    assert_eq!(
        labels(&found[1]),
        ["Fix the comments", "Telecommuting page"]
    );
    assert_eq!(first(&shell, "telecom", cx), "Telecommuting page");
    assert_eq!(first(&shell, "new", cx), "New session");
}

#[gpui_kit::test]
fn a_letter_too_many_finds_nothing_and_says_what_was_typed(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    with_sessions(cx, &shell, &["Sticky header"]);
    bind(&shell, cx);
    assert_eq!(first(&shell, "  HEADER ", cx), "Sticky header");
    assert_eq!(first(&shell, "header harbor", cx), "Sticky header");
    assert!(typed(&shell, "nothing like this", cx).is_empty());

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("nothing like this", cx));
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::PALETTE_NOTHING).visible()));
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx), "there is nothing to open"));
}

#[gpui_kit::test]
fn the_search_row_opens_the_palette_and_what_is_first_is_what_enter_opens(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, ready, events) = world();
    feed(&shell, cx, events);
    let cockpit = bind(&shell, cx);

    click(ids::SIDEBAR_SEARCH, cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::PALETTE).is_some());
        window.input("currency", cx);
    });
    frame(cx);
    press(cx, "enter");

    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.shown_session(), Some(ready.id));
    });
}

fn has_a_server(desk: &Desk) {
    let far = desk.repo.base.join("far.git");
    let far = far.to_string_lossy();
    desk.repo.git(&["init", "--bare", "--quiet", &far]);
    desk.repo.git(&["remote", "add", "origin", &far]);
}

#[gpui_kit::test]
fn only_the_steps_that_are_possible_now_are_offered(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    assert_eq!(offered(&shell, cx), [""; 0], "nothing is open");
    let desk = desk(&shell, cx);
    assert_eq!(offered(&shell, cx), ["End session"], "nothing has changed");

    desk.edit(cx);
    assert_eq!(offered(&shell, cx), ["Commit", "End session"]);
    assert_eq!(first(&shell, "comm", cx), "Commit");

    has_a_server(&desk);
    desk.repo.commit_all("Reword the notes");
    desk.wait_for(cx, "the commit and the server to be seen", |view| {
        view.files.is_empty() && view.remote
    });
    assert_eq!(offered(&shell, cx), ["Push", "End session"]);

    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.show_home(cx));
    assert_eq!(offered(&shell, cx), [""; 0], "Home is no session");
}

#[gpui_kit::test]
fn commit_leads_to_the_message_and_push_asks_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    bind(&shell, cx);
    desk.edit(cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("comm", cx));
    frame(cx);
    press(cx, "enter");
    cx.update(|window, cx| window.input("Reword the notes", cx));
    frame(cx);
    press(cx, "enter");
    desk.wait_for(cx, "the commit to be made", |view| view.files.is_empty());
    let subject = desk.repo.git(&["log", "-1", "--format=%s"]);
    assert_eq!(subject, "Reword the notes");

    has_a_server(&desk);
    let root = desk.repo.root.clone();
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.refresh_git(&root, cx));
    desk.wait_for(cx, "the server to be seen", |view| view.remote);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("push", cx));
    frame(cx);
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx), "it asks first"));
    press(cx, "enter");
    desk.wait_for(cx, "the commits to be on the server", |view| {
        view.snapshot.upstream.is_some() && view.snapshot.ahead == 0
    });
}

#[gpui_kit::test]
fn merge_and_the_end_of_a_session_are_a_word_away(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = yard::desk(&shell, cx);
    bind(&shell, cx);
    assert!(desk.start("usta/first", cx));
    let (id, slot) = desk.started(None, cx);
    crate::support::repo::write(&slot, "src/app.txt", "app, improved\n");
    commit_all(&slot, "improve the app");
    crate::support::wait_until(cx, "the worktree to be ready to merge", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.can_merge_slot(id))
    });
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("merge", cx));
    frame(cx);
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx), "it asks first"));
    press(cx, "enter");
    crate::support::wait_until(cx, "the merge to land in the project folder", |cx| {
        frame(cx);
        desk.repo.read("src/app.txt") == "app, improved\n"
    });

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("end ses", cx));
    frame(cx);
    press(cx, "enter");
    if cx.update(|window, cx| window.has_active_dialog(cx)) {
        press(cx, "enter");
    }
    desk.cockpit
        .read_with(cx, |cockpit, cx| assert!(!cockpit.is_running(id, cx)));
    assert!(!has_focus(cx, ids::PALETTE));
}
