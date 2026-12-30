use std::sync::Arc;
use std::time::Duration;

use ade_core::forge::{Author, Issue, Outcome, Standing};
use ade_core::{BusEvent, Project, QueuedTask, SessionId, TaskPlace, time};
use ade_forge::Body;
use ade_ui::{ids, new_task};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext};

use crate::queue_form::{opens_the_form, paused_queue_of, tasks};
use crate::support::forge::{ADDRESS, Server, There, pr_42};
use crate::support::keys::press;
use crate::support::repo::Repo;
use crate::support::settings::click;
use crate::support::stored::Stand;
use crate::support::{feed, frame, wait_until};

const PHRASE: &str = "Work on issue 12";
const BRANCH: &str = "issue-12-percent-field-accepts";

pub fn an_issue(number: u64, title: &str, text: &str) -> (Issue, Body) {
    let issue = Issue {
        number,
        title: title.to_owned(),
        url: None,
        labels: Vec::new(),
        author: Author {
            login: "devon".to_owned(),
            standing: Standing::Outsider,
        },
        is_open: true,
        changed_at: time::now(),
    };
    let body = Body {
        text: text.to_owned(),
        ..Body::default()
    };
    (issue, body)
}

pub fn a_queue_beside_a_server<'a>(
    server: &Arc<Server>,
    cx: &'a mut TestAppContext,
) -> (Stand, Repo, &'a mut VisualTestContext) {
    let repo = Repo::new();
    repo.git(&["remote", "add", "origin", ADDRESS]);
    let (stand, cx) = paused_queue_of(|_| Project::new("harbor", &repo.root), cx);
    let doors = Arc::new(There(Arc::clone(server)));
    stand
        .cockpit
        .update(cx, |cockpit, cx| cockpit.follow_prs(doors, cx));
    opens_the_form(&stand, cx);
    wait_until(cx, "the server of the project", |cx| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .server_of(cockpit.state().projects()[0].id)
                .is_some()
        })
    });
    (stand, repo, cx)
}

fn knows_an_issue() -> Arc<Server> {
    let server = Server::saying(pr_42(&[("test", Outcome::Passed)]));
    let text = "Type 120, the split goes over the sum.";
    *server.issues.lock().unwrap() = vec![an_issue(12, "Percent field accepts 120", text)];
    server
}

fn stands(cx: &mut VisualTestContext, id: &'static str) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(id).is_some())
}

fn waits_for(cx: &mut VisualTestContext, id: &'static str) {
    wait_until(cx, id, |cx| {
        cx.executor().advance_clock(Duration::from_millis(500));
        stands(cx, id)
    });
}

fn said_in(cx: &mut VisualTestContext, id: &'static str) -> String {
    cx.update(|window, _| {
        let found = texts(window);
        let there = found.iter().filter(|text| text.path().contains(&id.into()));
        let said: Vec<&str> = there.map(|text| text.text()).collect();
        said.join("\n")
    })
}

fn the_only_task(stand: &Stand, cx: &mut VisualTestContext) -> QueuedTask {
    wait_until(cx, "the task", |cx| tasks(stand, cx).len() == 1);
    tasks(stand, cx).remove(0)
}

#[gpui_kit::test]
fn a_link_and_a_number_show_the_title_and_the_branch(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (stand, _repo, cx) = a_queue_beside_a_server(&server, cx);
    let page = "https://github.com/harbor/app/issues/12";
    for written in ["#12", page] {
        press(cx, "cmd-a");
        cx.update(|window, cx| window.input(written, cx));
        waits_for(cx, ids::NEW_SESSION_ISSUE);
        let block = said_in(cx, ids::NEW_SESSION_ISSUE);
        for words in ["Percent field accepts 120", BRANCH, "goes over the sum"] {
            assert!(block.contains(words), "{words} in {block}");
        }
        click(ids::NEW_SESSION_ISSUE_AWAY, cx);
        assert!(!stands(cx, ids::NEW_SESSION_ISSUE));
    }
    assert!(tasks(&stand, cx).is_empty(), "nothing was added meanwhile");
}

#[gpui_kit::test]
fn enter_waits_for_the_issue_and_the_task_keeps_it(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (stand, _repo, cx) = a_queue_beside_a_server(&server, cx);
    cx.update(|window, cx| window.input("#12", cx));
    press(cx, "enter");
    assert!(tasks(&stand, cx).is_empty(), "the issue is read first");
    wait_until(cx, "the task", |cx| {
        cx.executor().advance_clock(Duration::from_millis(500));
        tasks(&stand, cx).len() == 1
    });
    let task = the_only_task(&stand, cx);
    let issue = task.issue.clone().expect("its issue");
    assert_eq!(
        (task.text.as_str(), task.place),
        (PHRASE, TaskPlace::NewCopy)
    );
    assert_eq!((issue.link.id.number, issue.branch.as_str()), (12, BRANCH));
    assert_eq!(task.name(), "Percent field accepts 120 #12");

    let session = SessionId::new();
    let mut begun = task.clone();
    begun.session_id = Some(session);
    feed(&stand.shell, cx, vec![BusEvent::QueueTask(Arc::new(begun))]);
    let linked = stand
        .cockpit
        .read_with(cx, |it, _| it.issue_of(session).cloned());
    assert_eq!(linked, Some(issue.link), "its pull request will close it");

    cx.update(|window, cx| new_task::edit(&stand.cockpit, task.id, window, cx));
    assert!(stands(cx, ids::NEW_SESSION_ISSUE), "a change shows it too");
}

#[gpui_kit::test]
fn an_issue_out_of_reach_says_why_and_stays_plain_text(cx: &mut TestAppContext) {
    let server = knows_an_issue();
    let (stand, _repo, cx) = a_queue_beside_a_server(&server, cx);
    cx.update(|window, cx| window.input("#77", cx));
    waits_for(cx, ids::NEW_SESSION_ISSUE_TOLD);
    wait_until(cx, "the answer", |cx| {
        frame(cx);
        cx.update(|window, _| {
            let told = window.try_find(ids::NEW_SESSION_ISSUE_TOLD);
            told.and_then(|told| told.label().map(str::to_owned))
        })
        .as_deref()
            == Some("There is no issue 77 here")
    });
    press(cx, "enter");
    let task = the_only_task(&stand, cx);
    assert_eq!((task.text.as_str(), task.issue), ("#77", None));
}
