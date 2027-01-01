use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, EventBus, EventId, PermissionDecision, Project, SessionId, Store,
    TaskSession, TraceEvent, TraceKind, TracePayload, time,
};
use ade_ui::address::{Address, Place};
use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::{Shell, ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::forge::{Server, followed, pr_42};
use crate::support::kept::{COPY_LINK, choose, kept, open};
use crate::support::{
    asked_with_a_rule, cockpit, feed, frame, open_on, open_session, session, trace, use_fake_agent,
    wait_until, world,
};

const AFTER_IT: usize = COPY_LINK + 1;

fn copied(cx: &mut VisualTestContext) -> String {
    let copied = cx.update(|_, cx| cx.read_from_clipboard()?.text());
    copied.unwrap_or_default()
}

fn copies(cx: &mut VisualTestContext, id: SessionId, item: usize) -> String {
    choose(cx, id, item);
    copied(cx)
}

fn follows(shell: &Entity<Shell>, cx: &mut VisualTestContext, link: &str) {
    let view = cockpit(shell, cx);
    cx.update(|window, cx| {
        toasts::clear(cx);
        view.update(cx, |view, cx| view.follow_an_address(link, window, cx));
    });
    frame(cx);
}

fn told(cx: &mut VisualTestContext) -> Vec<String> {
    let shown = cx.update(|_, cx| toasts::shown(cx));
    shown
        .iter()
        .map(|toast| toast.message().to_string())
        .collect()
}

fn goes_home(shell: &Entity<Shell>, cx: &mut VisualTestContext) {
    cockpit(shell, cx).update(cx, |view, cx| view.show_home(cx));
    frame(cx);
}

fn shown(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<SessionId> {
    cockpit(shell, cx).read_with(cx, |view, _| view.shown_session())
}

fn whole(session: SessionId) -> String {
    let place = Place::Session;
    Address { session, place }.to_string()
}

fn question(running: &TaskSession, decision: Option<PermissionDecision>) -> TraceEvent {
    trace(running, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "npm run build".to_owned(),
        asked: Some(asked_with_a_rule("npm run build")),
        decision,
        settled: None,
    })
}

#[gpui_kit::test]
fn a_link_from_the_menu_opens_its_session_again(cx: &mut TestAppContext) {
    let kept = kept(0);
    let [first, second] =
        ["Totals", "Receipts"].map(|title| session(&kept.project, title, AgentStatus::Working));
    let (shell, cx) = open(cx, &kept, &[&first, &second]);
    let link = copies(cx, first.id, COPY_LINK);
    assert_eq!(link, whole(first.id));
    assert_eq!(shown(&shell, cx), None);

    open_session(&shell, cx, second.id);
    follows(&shell, cx, &link);
    assert_eq!(shown(&shell, cx), Some(first.id));
    assert_eq!(told(cx), Vec::<String>::new());
}

#[gpui_kit::test]
fn an_earlier_session_is_found_in_the_store_and_stays_ended(cx: &mut TestAppContext) {
    let kept = kept(12);
    let (shell, cx) = open(cx, &kept, &[]);
    let id = kept.ended[9].id;
    let view = cockpit(&shell, cx);
    view.read_with(cx, |view, _| assert!(view.known_session(id).is_none()));

    follows(&shell, cx, &whole(id));
    wait_until(cx, "the earlier session", |cx| {
        shown(&shell, cx) == Some(id)
    });
    view.read_with(cx, |view, _| {
        let status = view.state().session(id).map(|it| it.agent_status);
        assert_eq!(status, Some(AgentStatus::Done));
    });
}

#[gpui_kit::test]
fn a_link_to_a_session_that_could_go_on_starts_no_agent(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&folder.path().join("usta.db")).unwrap());
    let harbor = Project::new("harbor_app", folder.path().join("harbor_app"));
    std::fs::create_dir_all(&harbor.root).unwrap();
    store.upsert_project(&harbor).unwrap();
    let ended: Vec<SessionId> = (0..12)
        .map(|age| {
            let mut ended = session(&harbor, &format!("Old task {age}"), AgentStatus::Done);
            ended.updated_at = time::now() - chrono::Duration::hours(age + 1);
            ended.agent_session = Some(format!("6020c294-1a2b-4c3d-8e9f-0011223344{age:02}"));
            store.upsert_session(&ended).unwrap();
            ended.id
        })
        .collect();
    let (shell, cx) = open_on(cx, &EventBus::new(64));
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let view = cockpit(&shell, cx);
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(harbor))]);
    view.update(cx, |view, cx| view.use_store(store, cx));
    frame(cx);
    let (in_the_store, at_hand) = (ended[9], ended[0]);
    view.read_with(cx, |view, _| {
        assert!(view.known_session(in_the_store).is_none())
    });

    for id in [in_the_store, at_hand] {
        follows(&shell, cx, &whole(id));
        wait_until(cx, "the earlier session", |cx| {
            shown(&shell, cx) == Some(id)
        });
        for _ in 0..8 {
            frame(cx);
        }
        view.read_with(cx, |view, cx| {
            let status = view.state().session(id).map(|it| it.agent_status);
            assert_eq!(status, Some(AgentStatus::Done));
            let runs = view.terminals().read(cx).running_agent(id, cx).is_some();
            assert!(!runs && !view.is_running(id, cx), "a link starts nothing");
        });
        assert_eq!(told(cx), Vec::<String>::new());
    }
    assert_eq!(agent.process(), "", "no agent was called");
}

#[gpui_kit::test]
fn an_archived_session_is_reached_by_its_link_and_stays_archived(cx: &mut TestAppContext) {
    let kept = kept(1);
    let mut archived = kept.ended[0].clone();
    archived.archived = true;
    kept.store.keep_marks(&archived).unwrap();
    assert!(kept.store.session(archived.id).unwrap().unwrap().archived);
    let (shell, cx) = open(cx, &kept, &[]);
    let id = archived.id;

    follows(&shell, cx, &whole(id));
    wait_until(cx, "the archived session", |cx| {
        shown(&shell, cx) == Some(id)
    });
    assert_eq!(told(cx), Vec::<String>::new());
    assert!(kept.store.session(id).unwrap().unwrap().archived);
}

#[gpui_kit::test]
fn a_link_to_a_deleted_session_says_so_on_home(cx: &mut TestAppContext) {
    let kept = kept(2);
    let (shell, cx) = open(cx, &kept, &[]);
    let (stays, goes) = (kept.ended[0].id, kept.ended[1].id);
    kept.store.delete_session(goes).unwrap();
    open_session(&shell, cx, stays);
    assert_eq!(shown(&shell, cx), Some(stays));

    follows(&shell, cx, &whole(goes));
    wait_until(cx, "the words", |cx| !told(cx).is_empty());
    assert_eq!(
        told(cx),
        ["This session is not in Usta: it was deleted, or the link is from another Mac"]
    );
    cockpit(&shell, cx).read_with(cx, |view, _| {
        assert_eq!(view.view(), CenterView::Home);
        assert!(view.state().session(goes).is_none());
    });
}

#[gpui_kit::test]
fn a_strange_link_does_nothing_but_say_so(cx: &mut TestAppContext) {
    let bus = EventBus::new(256);
    let mut replies = bus.subscribe();
    let (shell, cx) = open_on(cx, &bus);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let here = whole(running.id);
    let strange = [
        format!("{here}/allow"),
        format!("{here}?prompt=rm"),
        "usta://new?prompt=rm".to_owned(),
        "https://example.com".to_owned(),
    ];
    for link in strange {
        follows(&shell, cx, &link);
        assert_eq!(told(cx), ["Usta does not know this link"], "{link}");
        assert_eq!(shown(&shell, cx), Some(running.id), "{link}");
    }
    assert!(replies.try_recv().is_none());
}

#[gpui_kit::test]
fn a_link_to_a_question_leads_to_it_and_never_answers(cx: &mut TestAppContext) {
    let bus = EventBus::new(256);
    let mut replies = bus.subscribe();
    let (shell, cx) = open_on(cx, &bus);
    let (_, running, _, mut events) = world();
    let asks = question(&running, None);
    let card = asks.id;
    events.push(BusEvent::Trace(Arc::new(asks.clone())));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let link = copies(cx, running.id, AFTER_IT);
    let place = Place::Question(card);
    let session = running.id;
    assert_eq!(link, Address { session, place }.to_string());

    goes_home(&shell, cx);
    follows(&shell, cx, &link);
    assert_eq!(shown(&shell, cx), Some(running.id));
    assert_eq!(told(cx), Vec::<String>::new());
    cx.update(|window, _| {
        let allow = ids::permission_action(card, "allow");
        assert!(window.try_find(allow).is_some(), "the card still waits");
    });
    assert!(replies.try_recv().is_none(), "nothing went to the agent");

    let mut answered = question(&running, Some(PermissionDecision::AllowOnce)).finished();
    answered.id = card;
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(answered))]);
    goes_home(&shell, cx);
    for gone in [card, EventId::new()] {
        let place = Place::Question(gone);
        follows(&shell, cx, &Address { session, place }.to_string());
        assert_eq!(shown(&shell, cx), Some(running.id));
        assert_eq!(told(cx), ["This question no longer waits for an answer"]);
    }
}

#[gpui_kit::test]
fn a_link_to_a_pr_opens_the_changes_and_asks_the_server_for_nothing(cx: &mut TestAppContext) {
    let server = Server::saying(pr_42(&[]));
    let (desk, shell, cx) = followed(cx, &server);
    let id = desk.session;
    wait_until(cx, "the PR to be known", |cx| {
        desk.cockpit
            .read_with(cx, |view, _| view.address_of_the_pr(id).is_some())
    });
    let link = copies(cx, id, AFTER_IT);
    let pr = |number| {
        let place = Place::Pr(number);
        Address { session: id, place }.to_string()
    };
    assert_eq!(link, pr(42));

    desk.cockpit
        .update(cx, |view, cx| view.show_panel(PanelTab::Preview, cx));
    goes_home(&shell, cx);
    follows(&shell, cx, &link);
    assert_eq!(shown(&shell, cx), Some(id));
    let tab = desk.cockpit.read_with(cx, |view, _| view.panel_tab());
    assert_eq!(tab, PanelTab::Changes);
    assert_eq!(told(cx), Vec::<String>::new());

    follows(&shell, cx, &pr(7));
    assert_eq!(told(cx), ["The link is to an earlier PR of this session"]);
    for deed in ["create", "merge", "again", "delete", "close"] {
        assert_eq!(server.heard(deed), Vec::<String>::new());
    }
}
