use std::sync::Arc;

use ade_core::{AgentKind, AgentStatus, BusEvent, Project, SessionId, TaskSession};
use ade_ui::cockpit::CenterView;
use ade_ui::command_palette::{Earlier, Section, Sought, found, sections};
use ade_ui::{Shell, ids, session_menu, toasts};
use ade_words::{Tongue, here};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::keys::{bind, has_focus, press};
use crate::support::repo::{Repo, commit_all};
use crate::support::review::{Desk, desk};
use crate::support::settings::click;
use crate::support::{
    cockpit, feed, frame, later, open, project, session, wait_until, world, yard,
};

const STEPS: [&str; 5] = ["Commit", "Push", "Open PR", "Merge", "End session"];

fn labels(section: &Section) -> Vec<String> {
    let rows = section.rows.iter();
    rows.map(|row| row.label.to_string()).collect()
}

fn typed(shell: &Entity<Shell>, words: &str, cx: &mut VisualTestContext) -> Vec<Section> {
    cockpit(shell, cx).read_with(cx, |cockpit, cx| {
        found(
            &sections(cockpit, cx),
            (&[], Earlier::Last),
            &Sought::new(words),
        )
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
    let steps = STEPS;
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
    assert_eq!(
        first(&shell, "ыешслн", cx),
        "Sticky header",
        "the other keyboard"
    );

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("nothing like this", cx));
    wait_until(cx, "names and texts to be looked through", |cx| {
        later(cx);
        cx.update(|window, _| window.try_find(ids::PALETTE_NOTHING).is_some())
    });
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx), "there is nothing to open"));
}

#[gpui_kit::test]
fn the_search_row_opens_the_palette_and_what_is_first_is_what_enter_opens(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, ready, events) = world();
    feed(&shell, cx, events);
    let cockpit = bind(&shell, cx);

    click(ids::STRIP_SEARCH, cx);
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
    has_a_server_at(&desk.repo);
}

fn has_a_server_at(repo: &Repo) {
    let far = repo.base.join("far.git");
    let far = far.to_string_lossy();
    repo.git(&["init", "--bare", "--quiet", &far]);
    repo.git(&["remote", "add", "origin", &far]);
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
    let commit = typed(&shell, "comm", cx)[0].rows[0].aside().cloned();
    assert_eq!(commit.as_deref(), Some("1 file"));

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
    wait_until(cx, "the worktree to be ready to merge", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.can_merge_slot(id))
    });
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("merge", cx));
    frame(cx);
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx), "it asks first"));
    press(cx, "enter");
    wait_until(cx, "the merge to land in the project folder", |cx| {
        frame(cx);
        desk.repo.read("src/app.txt") == "app, improved\n"
    });

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("end ses", cx));
    frame(cx);
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx), "it asks first"));
    desk.cockpit
        .read_with(cx, |cockpit, cx| assert!(cockpit.is_running(id, cx)));
    press(cx, "enter");
    desk.cockpit
        .read_with(cx, |cockpit, cx| assert!(!cockpit.is_running(id, cx)));
    assert!(!has_focus(cx, ids::PALETTE));
}

#[gpui_kit::test]
fn the_question_promises_a_way_back_only_where_there_is_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor");
    let talked = |agent: AgentKind| {
        let mut session = session(&harbor, "Count the cart", AgentStatus::Idle);
        session.agent = agent;
        session.prompt = "Count the cart twice".to_owned();
        session.agent_session = (agent == AgentKind::Claude).then(|| "a-talk".to_owned());
        session
    };
    let claude = talked(AgentKind::Claude);
    let mut silent = talked(AgentKind::Claude);
    silent.agent_session = None;
    let others = [talked(AgentKind::Codex), talked(AgentKind::Shell), silent];
    let mut events = vec![BusEvent::Project(Arc::new(harbor.clone()))];
    for known in others.iter().chain([&claude]) {
        events.push(BusEvent::Session(Arc::new(known.clone())));
    }
    feed(&shell, cx, events);
    let stays = |id: SessionId, cx: &mut VisualTestContext| {
        cockpit(&shell, cx).read_with(cx, |cockpit, _| session_menu::what_stays(cockpit, id))
    };
    assert!(stays(claude.id, cx).contains("can be resumed"));
    for other in others {
        let told = stays(other.id, cx);
        assert!(told.contains("cannot be resumed"), "{:?}", other.agent);
    }
}

#[gpui_kit::test]
fn a_step_is_found_by_the_word_people_say_in_russian(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = yard::desk(&shell, cx);
    assert!(desk.start("usta/first", cx));
    let (id, slot) = desk.started(None, cx);
    has_a_server_at(&desk.repo);
    crate::support::repo::write(&slot, "src/app.txt", "app, improved\n");
    commit_all(&slot, "improve the app");
    wait_until(cx, "the worktree to be ready to merge", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.can_merge_slot(id))
    });
    let _here = here(Tongue::Russian);
    for (typed, named) in [
        ("мерж", "Влить"),
        ("вли", "Влить"),
        ("слить", "Влить"),
        ("пуш", "Отправить на сервер"),
        ("запуш", "Отправить на сервер"),
        ("отправ", "Отправить на сервер"),
    ] {
        assert_eq!(first(&shell, typed, cx), named, "{typed}");
    }
    crate::support::repo::write(&slot, "src/app.txt", "app, once more\n");
    wait_until(cx, "the edit to be seen", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.can_commit())
    });
    for typed in ["комм", "коммит", "закомм", "comm"] {
        assert_eq!(first(&shell, typed, cx), "Закоммитить", "{typed}");
    }
}

#[gpui_kit::test]
fn an_empty_palette_leaves_room_for_the_commands(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut events = Vec::new();
    let mut waiting = Vec::new();
    for name in ["harbor", "atlas", "ledger", "pulse", "harbor"] {
        let mut project = project(name);
        project.root = format!("/work/{}/{name}", events.len()).into();
        for at in 0..2 {
            let status = match at {
                0 => AgentStatus::NeedsYou,
                _ => AgentStatus::Idle,
            };
            let session = session(&project, &format!("{name} {at} {}", waiting.len()), status);
            if status == AgentStatus::NeedsYou {
                waiting.push(session.id);
            }
            events.push(BusEvent::Session(Arc::new(session)));
        }
        events.push(BusEvent::Project(Arc::new(project)));
    }
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.open_session(waiting[0], cx));

    let shown = typed(&shell, "", cx);
    let counted: Vec<(&str, usize)> = shown
        .iter()
        .map(|section| (section.title, section.rows.len()))
        .collect();
    assert_eq!(counted[..2], [("Sessions", 4 + 3), ("Projects", 3)]);
    let open = "harbor 0 0".to_owned();
    assert!(!labels(&shown[0]).contains(&open));
    assert_eq!(first(&shell, &open, cx), open, "it is still found");
    let folders = |typed: &[Section]| {
        let projects = typed.iter().find(|section| section.title == "Projects");
        let rows = projects.map(|section| section.rows.iter());
        let asides = rows.into_iter().flatten().map(|row| row.aside().is_some());
        asides.collect::<Vec<bool>>()
    };
    assert_eq!(folders(&typed(&shell, "harbor", cx)), [true, true]);
    assert_eq!(folders(&typed(&shell, "atlas", cx)), [false]);
}

fn told(cx: &mut VisualTestContext) -> Vec<String> {
    let shown = cx.update(|_, cx| toasts::shown(cx));
    let said = shown.iter().map(|toast| toast.message().to_string());
    said.collect()
}

#[gpui_kit::test]
fn a_step_that_became_impossible_while_the_palette_was_open_says_so(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    bind(&shell, cx);
    desk.edit(cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("comm", cx));
    frame(cx);
    desk.repo.git(&["checkout", "--", "."]);
    desk.wait_for(cx, "the edit to be gone", |view| view.files.is_empty());
    press(cx, "enter");

    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
    assert_eq!(told(cx), ["Not possible any more"]);
}

#[gpui_kit::test]
fn a_step_belongs_to_the_session_it_was_offered_for(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let desk = desk(&shell, cx);
    let other = desk.start_another(cx);
    bind(&shell, cx);
    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("end ses", cx));
    frame(cx);
    desk.open(desk.session, cx);
    press(cx, "enter");

    cx.update(|window, cx| assert!(!window.has_active_dialog(cx), "nothing is asked"));
    assert_eq!(told(cx), ["Not possible any more"]);
    desk.cockpit.read_with(cx, |cockpit, cx| {
        assert!(cockpit.is_running(other, cx) && cockpit.is_running(desk.session, cx));
    });
}

#[gpui_kit::test]
fn a_session_that_waits_wears_its_dot_in_the_palette(cx: &mut TestAppContext) {
    let mut desk = crate::strip::desk(2, cx);
    let (works, asks) = (desk.sessions[0].clone(), desk.sessions[1].clone());
    desk.tells(&asks, AgentStatus::NeedsYou);
    desk.click(ids::STRIP_SEARCH);
    assert!(desk.sees(ids::flag("palette-waits", asks.id)));
    assert!(!desk.sees(ids::flag("palette-waits", works.id)));
}
