#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusRecv, EventBus, PermissionDecision, Project, QuestionAnswer,
    SessionId, SessionTask, Stage, Surface, TaskSession, TraceEvent, TraceKind, TracePayload,
    UserReply,
};
use ade_ui::cockpit::{CenterView, GroupKey, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

fn open(cx: &mut TestAppContext, bus: Option<EventBus>) -> (Entity<Shell>, &mut VisualTestContext) {
    cx.update(gpui_kit::init);
    cx.add_window_view(|window, cx| Shell::new(None, bus, window, cx))
}

fn feed(shell: &Entity<Shell>, cx: &mut VisualTestContext, events: Vec<BusEvent>) {
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(events.into_iter().map(BusRecv::Event).collect(), cx);
    });
    frame(cx);
}

fn frame(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.render_frame(cx));
}

fn open_session(shell: &Entity<Shell>, cx: &mut VisualTestContext, id: SessionId) {
    let cockpit = shell.read_with(cx, |shell, _| shell.cockpit().clone());
    cockpit.update(cx, |cockpit, cx| cockpit.open_session(id, cx));
    frame(cx);
}

fn project(name: &str) -> Project {
    Project::new(name, format!("/work/{name}")).with_surfaces([Surface::IosSim, Surface::Android])
}

fn session(project: &Project, title: &str, status: AgentStatus) -> TaskSession {
    TaskSession::new(title, "Do the thing", project.root.clone())
        .with_project(project.id)
        .with_agent_status(status)
        .with_tasks(vec![SessionTask::new("First step")])
}

fn trace(session: &TaskSession, kind: TraceKind, summary: &str) -> TraceEvent {
    TraceEvent::new(session.id, Stage::Implementer, "claude", kind, summary)
}

fn world() -> (Project, TaskSession, TaskSession, Vec<BusEvent>) {
    let harbor = project("harbor_app");
    let running = session(&harbor, "Biometric unlock", AgentStatus::Working);
    let ready = session(&harbor, "Currency picker", AgentStatus::ReadyForReview);
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(running.clone())),
        BusEvent::Session(Arc::new(ready.clone())),
    ];
    (harbor, running, ready, events)
}

#[gpui_kit::test]
fn home_shows_a_card_per_session_and_opens_one_on_click(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);

    cx.update(|window, _| {
        assert!(window.find(ids::home_card(running.id)).visible());
        assert!(window.find(ids::home_card(ready.id)).visible());
        assert!(window.try_find(ids::COMPOSER).is_none());
    });

    cx.update(|window, cx| window.click(ids::home_card(running.id), cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        let cockpit = shell.cockpit().read(cx);
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.selected(), Some(running.id));
    });
    cx.update(|window, _| {
        assert!(window.find(ids::COMPOSER).visible());
        assert!(window.find(ids::TASKS_LIST).visible());
        assert!(window.try_find(ids::home_card(ready.id)).is_none());
    });

    cx.update(|window, cx| window.click(ids::SIDEBAR_HOME, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.cockpit().read(cx).view(), CenterView::Home);
    });
}

#[gpui_kit::test]
fn the_pending_toggle_keeps_only_sessions_that_wait_for_the_user(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);

    cx.update(|window, cx| window.click(ids::HOME_PENDING, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(shell.cockpit().read(cx).pending_only());
    });
    cx.update(|window, _| {
        assert!(window.try_find(ids::home_card(running.id)).is_none());
        assert!(window.find(ids::home_card(ready.id)).visible());
    });
}

#[gpui_kit::test]
fn review_opens_the_session_with_the_changes_panel(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, ready, mut events) = world();
    let edit = trace(&ready, TraceKind::FileEdit, "lib/trip/picker.dart")
        .with_payload(TracePayload::FileEdit {
            path: "lib/trip/picker.dart".to_owned(),
            added: 12,
            removed: 3,
            diff: "@@ -1,3 +1,12 @@\n-old\n+new".to_owned(),
        })
        .finished();
    events.push(BusEvent::Trace(Arc::new(edit)));
    feed(&shell, cx, events);

    cx.update(|window, cx| window.click(ids::home_review(ready.id), cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        let cockpit = shell.cockpit().read(cx);
        assert_eq!(cockpit.selected(), Some(ready.id));
        assert_eq!(cockpit.panel_tab(), PanelTab::Changes);
        assert!(
            !shell
                .panel()
                .read(cx)
                .is_viewed(ready.id, "lib/trip/picker.dart")
        );
    });

    cx.update(|window, cx| {
        assert!(
            window
                .find(ids::changed_file("lib/trip/picker.dart"))
                .visible()
        );
        assert_eq!(window.find(ids::CHANGES_COMMIT).disabled(), Some(true));
        window.click(ids::viewed("lib/trip/picker.dart"), cx);
    });
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(
            shell
                .panel()
                .read(cx)
                .is_viewed(ready.id, "lib/trip/picker.dart")
        );
    });

    cx.update(|window, cx| window.within(ids::PANEL_TABS).click(1usize, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.cockpit().read(cx).panel_tab(), PanelTab::Preview);
    });

    cx.update(|window, cx| window.click(ids::SESSION_PANEL_TOGGLE, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(shell.cockpit().read(cx).panel_collapsed());
    });
    cx.update(|window, _| assert!(window.try_find(ids::PANEL_TABS).is_none()));
}

#[gpui_kit::test]
fn a_tool_row_expands_inline_and_collapses_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, mut events) = world();
    let prompt = trace(&running, TraceKind::Prompt, "Add biometric unlock").finished();
    let command = trace(&running, TraceKind::Command, "flutter test")
        .with_payload(TracePayload::Command {
            command: "flutter test".to_owned(),
            exit_code: Some(0),
            output: "All tests passed!".to_owned(),
        })
        .finished();
    let row = command.id;
    events.push(BusEvent::Trace(Arc::new(prompt)));
    events.push(BusEvent::Trace(Arc::new(command)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.session().read(cx).row_count(), 2);
    });
    cx.update(|window, cx| {
        assert!(window.find(ids::timeline_row(row)).visible());
        assert!(window.try_find(ids::timeline_detail(row)).is_none());
        window.click(ids::timeline_row(row), cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.find(ids::timeline_detail(row)).visible());
        window.click(ids::timeline_row(row), cx);
    });
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::timeline_detail(row)).is_none()));

    let later = trace(&running, TraceKind::Message, "All green.").finished();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(later))]);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.session().read(cx).row_count(), 3);
    });
}

fn next_reply(subscription: &mut ade_core::BusSubscription) -> UserReply {
    match subscription.try_recv() {
        Some(BusRecv::Event(BusEvent::Reply(reply))) => (*reply).clone(),
        other => panic!("expected a reply on the bus, got {other:?}"),
    }
}

#[gpui_kit::test]
fn a_permission_card_sends_the_decision_the_user_clicked(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut subscription = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let request =
        trace(&running, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "Bash:flutter pub add local_auth".to_owned(),
            tool: "Bash".to_owned(),
            detail: "flutter pub add local_auth".to_owned(),
            decision: None,
        });
    let card = request.id;
    events.push(BusEvent::Trace(Arc::new(request.clone())));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    cx.update(|window, cx| {
        assert!(window.find(ids::permission_card(card)).visible());
        window.click(ids::permission_action(card, "deny"), cx);
    });
    assert_eq!(
        next_reply(&mut subscription),
        UserReply::Permission {
            session_id: running.id,
            request_id: "Bash:flutter pub add local_auth".to_owned(),
            decision: PermissionDecision::Deny,
        }
    );
    cx.update(|window, cx| window.click(ids::permission_action(card, "always"), cx));
    assert!(matches!(
        next_reply(&mut subscription),
        UserReply::Permission {
            decision: PermissionDecision::AllowAlways,
            ..
        }
    ));

    let decided = request
        .with_payload(TracePayload::Permission {
            request_id: "Bash:flutter pub add local_auth".to_owned(),
            tool: "Bash".to_owned(),
            detail: "flutter pub add local_auth".to_owned(),
            decision: Some(PermissionDecision::Deny),
        })
        .finished();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(decided))]);
    cx.update(|window, _| {
        assert!(window.find(ids::permission_card(card)).visible());
        assert!(
            window
                .try_find(ids::permission_action(card, "deny"))
                .is_none()
        );
    });
}

#[gpui_kit::test]
fn a_question_card_needs_a_choice_before_continue(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut subscription = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let question = trace(&running, TraceKind::Question, "No biometrics enrolled").with_payload(
        TracePayload::Question {
            request_id: "question:enrolment".to_owned(),
            question: "What should happen with no biometrics enrolled?".to_owned(),
            options: vec![
                "Hide the button".to_owned(),
                "Explain how to enrol".to_owned(),
            ],
            answer: None,
        },
    );
    let card = question.id;
    events.push(BusEvent::Trace(Arc::new(question)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    cx.update(|window, cx| {
        let proceed = window.find(ids::question_action(card, "continue"));
        assert_eq!(proceed.disabled(), Some(true));
        window.click(ids::question_action(card, "continue"), cx);
    });
    assert!(subscription.try_recv().is_none());

    cx.update(|window, cx| window.click(ids::question_option(card, 1), cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.session().read(cx).choice(card), Some(1));
    });
    cx.update(|window, cx| window.click(ids::question_action(card, "continue"), cx));
    assert_eq!(
        next_reply(&mut subscription),
        UserReply::Question {
            session_id: running.id,
            request_id: "question:enrolment".to_owned(),
            answer: QuestionAnswer::Chosen { index: 1 },
        }
    );

    cx.update(|window, cx| window.click(ids::question_action(card, "skip"), cx));
    assert!(matches!(
        next_reply(&mut subscription),
        UserReply::Question {
            answer: QuestionAnswer::Skipped,
            ..
        }
    ));
}

#[gpui_kit::test]
fn the_sidebar_groups_sessions_collapses_groups_and_pins(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (harbor, running, ready, events) = world();
    feed(&shell, cx, events);

    cx.update(|window, cx| {
        assert!(window.find(ids::sidebar_session(running.id)).visible());
        assert!(window.find(ids::sidebar_session(ready.id)).visible());
        assert!(
            window
                .try_find(ids::sidebar_group(GroupKey::Pinned))
                .is_none()
        );
        window.click(ids::sidebar_group(GroupKey::Working), cx);
    });
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(shell.sidebar().read(cx).is_collapsed(GroupKey::Working));
    });
    cx.update(|window, cx| {
        assert!(window.try_find(ids::sidebar_session(running.id)).is_none());
        assert!(
            window
                .find(ids::sidebar_group(GroupKey::Project(harbor.id)))
                .visible()
        );
        window.click(ids::sidebar_session(ready.id), cx);
    });
    frame(cx);

    cx.update(|window, cx| window.click(ids::SESSION_PIN, cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(shell.cockpit().read(cx).is_pinned(ready.id));
    });
    cx.update(|window, _| {
        assert!(window.find(ids::sidebar_group(GroupKey::Pinned)).visible());
    });
}

#[gpui_kit::test]
fn typing_in_the_sidebar_search_filters_sessions(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);

    cx.update(|window, cx| {
        window.click(ids::SIDEBAR_SEARCH, cx);
        window.input("currency", cx);
    });
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::sidebar_session(running.id)).is_none());
        assert!(window.find(ids::sidebar_session(ready.id)).visible());
    });
}
