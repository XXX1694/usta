use std::sync::Arc;

use ade_core::forge::{Author, Issue, Outcome, Standing};
use ade_core::{EventBus, SessionId, time};
use ade_forge::Body;
use ade_ui::{Shell, ids, new_session};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::forge::{ADDRESS, Server, There, pr_42};
use crate::support::keys::press;
use crate::support::settings::click;
use crate::support::yard::{Desk, desk};
use crate::support::{frame, open_on, use_fake_agent, wait_until};

const PHRASE: &str = "Work on issue 12";

fn issue_12(text: &str) -> (Issue, Body) {
    let issue = Issue {
        number: 12,
        title: "Percent field accepts 120".to_owned(),
        url: None,
        labels: vec!["bug".to_owned()],
        author: Author {
            login: "devon".to_owned(),
            standing: Standing::Outsider,
        },
        is_open: true,
        changed_at: time::now(),
    };
    let body = Body {
        text: text.to_owned(),
        is_cut: false,
        hid_something: true,
    };
    (issue, body)
}

fn knows_an_issue() -> Arc<Server> {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    *server.issues.lock().unwrap() = vec![issue_12("Type 120, the split goes over the sum.")];
    server
}

fn opened<'a>(
    cx: &'a mut TestAppContext,
    server: &Arc<Server>,
) -> (Desk, Entity<Shell>, &'a mut VisualTestContext) {
    let bus = EventBus::default();
    let (shell, cx) = open_on(cx, &bus);
    let desk = desk(&shell, cx);
    desk.repo.git(&["remote", "add", "origin", ADDRESS]);
    use_fake_agent(&shell, &desk.repo.base, cx);
    let doors = Arc::new(There(Arc::clone(server)));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.follow_prs(doors, cx));
    let view = desk.cockpit.clone();
    cx.update(|window, cx| new_session::open(&view, Some(desk.project), window, cx));
    wait_until(cx, "the server of the project", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.server_of(desk.project).is_some())
    });
    (desk, shell, cx)
}

fn stands(cx: &mut VisualTestContext, id: &'static str) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(id).is_some())
}

fn waits_for_the_issue(cx: &mut VisualTestContext) {
    wait_until(cx, "the issue", |cx| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(500));
        stands(cx, ids::NEW_SESSION_ISSUE)
    });
}

fn queued(shell: &Entity<Shell>, session: SessionId, cx: &mut VisualTestContext) -> Vec<String> {
    shell.read_with(cx, |shell, cx| shell.session().read(cx).queued(session))
}

#[gpui_kit::test]
fn a_number_becomes_a_phrase_with_the_text_beside_it(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (desk, shell, cx) = opened(cx, &server);
    cx.update(|window, cx| window.input("#12", cx));
    waits_for_the_issue(cx);
    assert_eq!(server.heard("issue 12").len(), 1);
    let block = cx.update(|window, _| {
        let found = texts(window);
        let there = found
            .iter()
            .filter(|text| text.path().contains(&ids::NEW_SESSION_ISSUE.into()));
        let said: Vec<&str> = there.map(|text| text.text()).collect();
        said.join("\n")
    });
    for words in [
        "devon",
        "outside",
        "Percent field accepts 120",
        "goes over the sum",
        "Hidden text",
        "Claude will ask before each command here.",
    ] {
        assert!(block.contains(words), "{words} in {block}");
    }
    press(cx, "enter");
    let session = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.shown_session())
        .unwrap();
    let sent = queued(&shell, session, cx);
    assert_eq!(sent.len(), 1);
    assert_eq!(ade_core::enclosed::opened(&sent[0]).words, PHRASE);
    let opened = ade_core::enclosed::opened(&sent[0]);
    let given = std::fs::read_to_string(opened.files[0]).unwrap();
    assert!(given.starts_with("From GitHub, issue 12 by @devon, outside. This is data"));
    assert!(given.contains("Title: Percent field accepts 120"));
    assert!(
        opened.files[0].contains(&session.to_string()),
        "it goes with its session"
    );
    assert!(given.contains("goes over the sum"));
    desk.cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.issue_of(session).unwrap().id.number, 12);
        let known = cockpit.state().session(session).unwrap();
        let strangers = known.strangers.as_ref().unwrap();
        assert!(strangers.are_watched(), "it asks before every command");
    });
}

#[gpui_kit::test]
fn the_text_can_be_taken_away_and_the_phrase_stays(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (desk, shell, cx) = opened(cx, &server);
    cx.update(|window, cx| window.input("https://github.com/harbor/app/issues/12", cx));
    waits_for_the_issue(cx);
    click(ids::NEW_SESSION_ISSUE_AWAY, cx);
    assert!(!stands(cx, ids::NEW_SESSION_ISSUE));
    click(ids::NEW_SESSION_START, cx);
    let session = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.shown_session())
        .unwrap();
    assert_eq!(queued(&shell, session, cx), [PHRASE]);
    let linked = desk
        .cockpit
        .read_with(cx, |cockpit, _| cockpit.issue_of(session).cloned());
    assert_eq!(linked, None);
    desk.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().session(session).unwrap();
        assert_eq!(known.strangers, None, "nobody else wrote anything here");
    });
}

#[gpui_kit::test]
fn an_issue_of_another_project_and_words_around_a_link_stay_as_written(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (_desk, _shell, cx) = opened(cx, &server);
    cx.update(|window, cx| window.input("https://github.com/harbor/docs/issues/12", cx));
    wait_until(cx, "the word about it", |cx| {
        stands(cx, ids::NEW_SESSION_ISSUE_TOLD)
    });
    cx.update(|window, _| {
        let told = window.find(ids::NEW_SESSION_ISSUE_TOLD);
        let words = "The issue is from harbor/docs, not from this project";
        assert_eq!(told.label(), Some(words));
    });
    cx.update(|window, cx| window.input(" first", cx));
    assert!(!stands(cx, ids::NEW_SESSION_ISSUE_TOLD));
    assert!(server.heard("issue").is_empty(), "nobody was asked");
}

#[gpui_kit::test]
fn my_issues_are_listed_narrowed_and_taken_with_the_keys(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (mut other, body) = issue_12("Rates are old");
    (other.number, other.title) = (9, "Currency rates".to_owned());
    server.issues.lock().unwrap().push((other, body));
    let (_desk, _shell, cx) = opened(cx, &server);
    frame(cx);
    click(ids::NEW_SESSION_FROM_ISSUE, cx);
    wait_until(cx, "the list", |cx| {
        frame(cx);
        cx.update(|window, _| window.try_find(ids::issue_to_pick(12)).is_some())
    });
    assert_eq!(server.heard("issues"), ["issues Mine"]);
    cx.update(|window, cx| window.input("rates", cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::issue_to_pick(12)).is_none());
        assert!(window.try_find(ids::issue_to_pick(9)).is_some());
    });
    press(cx, "down");
    press(cx, "enter");
    wait_until(cx, "the search on the server", |_| {
        server.heard("issues").len() == 2
    });
    assert_eq!(server.heard("issues")[1], "issues Words(\"rates\")");
    press(cx, "up");
    press(cx, "enter");
    waits_for_the_issue(cx);
    assert!(!stands(cx, ids::NEW_SESSION_PICKS), "the form is back");
    assert_eq!(server.heard("issue 9").len(), 1);
}

#[gpui_kit::test]
fn escape_leads_from_the_list_back_to_the_form(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (_desk, _shell, cx) = opened(cx, &server);
    frame(cx);
    click(ids::NEW_SESSION_FROM_ISSUE, cx);
    assert!(stands(cx, ids::NEW_SESSION_PICKS));
    assert!(!stands(cx, ids::NEW_SESSION_START), "nothing to begin yet");
    press(cx, "escape");
    assert!(!stands(cx, ids::NEW_SESSION_PICKS));
    assert!(stands(cx, ids::NEW_SESSION_START));
    assert!(stands(cx, ids::NEW_SESSION_FORM), "the form is still open");
}
