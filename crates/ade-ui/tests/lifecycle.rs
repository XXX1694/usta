#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use ade_board::{BoardState, Limit, RunIs, RunState};
use ade_core::{
    AgentKind, AgentStatus, BusEvent, BusRecv, EventBus, PermissionDecision, PermissionMode,
    Project, QuestionAnswer, Store, TraceKind, TracePayload, UserReply,
};
use ade_ui::cockpit::{CenterView, Choices, PanelTab};
use ade_ui::{ids, quit, shortcuts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{SystemNotificationResponse, TestAppContext, VisualTestContext};

use support::wakeups::pass;
use support::{
    agent_screen, cockpit, feed, frame, next_reply, open, open_session, project, session, trace,
    use_fake_agent, use_plain_shell, wait_until, world,
};

const ARRIVED: usize = 40;

#[gpui_kit::test]
fn a_restored_session_shows_its_history_with_nothing_left_waiting(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let ended = session(&harbor, "Biometric unlock", AgentStatus::Done);
    let said = trace(&ended, TraceKind::Message, "Added the unlock button").finished();
    let asked =
        trace(&ended, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "Bash:flutter test".to_owned(),
            tool: "Bash".to_owned(),
            detail: "flutter test".to_owned(),
            asked: None,
            decision: None,
        });
    let known = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(ended.clone())),
    ];
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.record(&known).unwrap();
    store
        .record(&[
            BusEvent::Trace(Arc::new(said.clone())),
            BusEvent::Trace(Arc::new(asked.clone())),
        ])
        .unwrap();

    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store.clone(), cx));
    feed(&shell, cx, known);
    cockpit.read_with(cx, |cockpit, _| {
        assert!(
            cockpit
                .state()
                .timeline(ended.id)
                .is_none_or(|rows| rows.is_empty())
        );
    });

    open_session(&shell, cx, ended.id);
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        let timeline = cockpit.state().timeline(ended.id).unwrap();
        assert!(timeline.event(said.id).is_some());
        let card = timeline.event(asked.id).unwrap();
        assert!(card.is_settled());
        assert!(matches!(
            card.payload,
            TracePayload::Permission {
                decision: Some(PermissionDecision::Cancelled),
                ..
            }
        ));
        assert!(timeline.awaiting_user().is_none());
    });
    cx.update(|window, _| {
        assert!(
            window
                .try_find(ids::permission_action(asked.id, "allow"))
                .is_none()
        );
    });
}

#[gpui_kit::test]
fn after_a_lag_the_cockpit_reads_what_it_missed_from_the_store(cx: &mut TestAppContext) {
    let (_, running, _, events) = world();
    let store = Arc::new(Store::open_in_memory().unwrap());
    store.record(&events).unwrap();
    let mut waiting = running.clone();
    waiting.agent_status = AgentStatus::NeedsYou;
    waiting.attention = Some("Allow Bash: flutter test".to_owned());
    waiting.updated_at = running.updated_at + Duration::from_secs(5);
    let missed = trace(&running, TraceKind::Message, "The tests are next").finished();
    store
        .record(&[
            BusEvent::Session(Arc::new(waiting.clone())),
            BusEvent::Trace(Arc::new(missed.clone())),
        ])
        .unwrap();

    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store.clone(), cx));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(vec![BusRecv::Lagged(2)], cx);
    });
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.skipped_events(), 2);
        let known = cockpit.state().session(running.id).unwrap();
        assert_eq!(known.agent_status, AgentStatus::Working);
    });

    cx.executor().advance_clock(Duration::from_millis(500));
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.skipped_events(), 0);
        let known = cockpit.state().session(running.id).unwrap();
        assert_eq!(known.agent_status, AgentStatus::NeedsYou);
        let timeline = cockpit.state().timeline(running.id).unwrap();
        assert!(timeline.event(missed.id).is_some());
    });
}

#[gpui_kit::test]
fn quitting_asks_first_while_a_scenario_plays(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    let desk = cx.update(|_, cx| cockpit.read(cx).desk().clone());
    let state = |is: RunIs| {
        let run = RunState {
            id: "1".to_owned(),
            scenario: "Sign in".to_owned(),
            is,
            ..RunState::default()
        };
        Arc::new(BoardState {
            limit: Limit::of_this_mac(),
            runs: vec![Arc::new(run)],
        })
    };
    desk.update(cx, |desk, cx| desk.receive(state(RunIs::Going), cx));
    let warning = cx.update(|_, cx| quit::blocker(&cockpit, cx)).unwrap();
    assert!(
        warning.contains("\u{201c}Sign in\u{201d} is still running"),
        "{warning}"
    );
    desk.update(cx, |desk, cx| desk.receive(state(RunIs::Passed), cx));
    assert_eq!(cx.update(|_, cx| quit::blocker(&cockpit, cx)), None);
}

#[gpui_kit::test]
fn quitting_asks_first_while_a_terminal_is_running(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let cockpit = cockpit(&shell, cx);
    assert_eq!(cx.update(|_, cx| quit::blocker(&cockpit, cx)), None);

    cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", folder.path()), cx);
            cockpit.start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
        })
    })
    .unwrap();
    wait_until(cx, "the terminal to run", |cx| {
        cx.update(|_, cx| quit::blocker(&cockpit, cx)).is_some()
    });
    let warning = cx.update(|_, cx| quit::blocker(&cockpit, cx)).unwrap();
    assert!(
        warning.ends_with("One terminal is still running and will be stopped."),
        "{warning}"
    );

    let left = cx.update(|window, cx| quit::request(&cockpit, window, cx));
    assert!(!left);
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.has_active_dialog(cx));
        window.close_all_dialogs(cx);
    });
    frame(cx);
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));

    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    cx.simulate_keystrokes("cmd-q");
    frame(cx);
    cx.simulate_keystrokes("cmd-q");
    frame(cx);
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    cx.simulate_keystrokes("escape");
    frame(cx);
    cx.update(|window, cx| {
        assert!(!window.has_active_dialog(cx), "one question, asked once");
    });

    cx.simulate_keystrokes("cmd-n");
    frame(cx);
    cx.simulate_keystrokes("cmd-q");
    frame(cx);
    cx.simulate_keystrokes("escape");
    frame(cx);
    cx.update(|window, cx| {
        assert!(
            window.has_active_dialog(cx),
            "it is asked over a dialog too"
        );
    });
    cx.simulate_keystrokes("escape");
    frame(cx);
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));

    let collapsed = cockpit.read_with(cx, |cockpit, _| cockpit.panel_collapsed());
    cx.simulate_keystrokes("ctrl-`");
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_ne!(cockpit.panel_collapsed(), collapsed);
    });

    cx.simulate_keystrokes("cmd-n");
    frame(cx);
    cx.update(|window, _| assert!(window.find(ids::NEW_SESSION_FORM).visible()));
}

#[gpui_kit::test]
fn a_session_that_needs_the_user_is_announced_and_a_click_opens_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| cx.set_app_identity("dev.usta.test", "Usta"));
    let cockpit = cockpit(&shell, cx);
    let (_, running, ready, events) = world();
    feed(&shell, cx, events);
    cx.update(|_, cx| assert!(ade_ui::toasts::shown(cx).is_empty()));
    assert!(cx.shown_system_notifications().is_empty());

    let mut waiting = running.clone();
    waiting.agent_status = AgentStatus::NeedsYou;
    waiting.attention = Some("Allow Bash: flutter test".to_owned());
    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(waiting.clone()))],
    );
    cx.update(|_, cx| assert!(ade_ui::toasts::shown(cx).is_empty()));
    let shown = cx.shown_system_notifications();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].title.as_ref(), "Biometric unlock");
    assert_eq!(shown[0].body.as_ref(), "Allow Bash: flutter test");

    feed(&shell, cx, vec![BusEvent::Session(Arc::new(waiting))]);
    assert_eq!(cx.shown_system_notifications().len(), 1);

    cx.simulate_system_notification_response(SystemNotificationResponse {
        tag: shown[0].tag.clone(),
        action_id: None,
    });
    frame(cx);
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.view(), CenterView::Session);
        assert_eq!(cockpit.selected(), Some(running.id));
    });

    open_session(&shell, cx, ready.id);
    let mut asking = ready.clone();
    asking.agent_status = AgentStatus::NeedsYou;
    asking.attention = Some("Which currency list?".to_owned());
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(asking))]);
    assert_eq!(cx.shown_system_notifications().len(), 1);
    cx.update(|_, cx| assert!(ade_ui::toasts::shown(cx).is_empty()));

    feed(
        &shell,
        cx,
        vec![BusEvent::Session(Arc::new(running.clone()))],
    );
    cockpit.update(cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
    frame(cx);
    let mut again = running.clone();
    again.agent_status = AgentStatus::NeedsYou;
    again.attention = Some("Allow Bash: flutter analyze".to_owned());
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(again))]);
    cx.update(|_, cx| assert_eq!(ade_ui::toasts::shown(cx).len(), 1));
}

#[gpui_kit::test]
fn a_question_can_be_left_to_the_terminal_while_the_agent_runs(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let mut heard = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = cx
        .update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| {
                let project =
                    cockpit.register_project(Project::new("harbor_app", folder.path()), cx);
                cockpit.start_session(
                    project,
                    Choices::default().with_mode(PermissionMode::Default),
                    window,
                    cx,
                )
            })
        })
        .unwrap();
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    let running = cockpit.read_with(cx, |cockpit, _| {
        (**cockpit.state().session(id).unwrap()).clone()
    });
    let question = trace(&running, TraceKind::Question, "Which currency list?").with_payload(
        TracePayload::Question {
            request_id: "question:currencies".to_owned(),
            question: "Which currency list?".to_owned(),
            options: vec!["ISO 4217".to_owned(), "Only the big five".to_owned()],
            answer: None,
        },
    );
    let card = question.id;
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(question))]);
    cockpit.update(cx, |cockpit, cx| cockpit.show_panel(PanelTab::Changes, cx));
    pass(ARRIVED, cx);
    while heard.try_recv().is_some() {}

    cx.update(|window, cx| {
        let skip = window.find(ids::question_action(card, "skip"));
        assert_eq!(skip.label(), Some("Answer in terminal"));
        window.click(ids::question_action(card, "skip"), cx);
    });
    frame(cx);
    assert_eq!(
        next_reply(&mut heard),
        UserReply::Question {
            session_id: id,
            request_id: "question:currencies".to_owned(),
            answer: QuestionAnswer::Skipped,
        }
    );
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.panel_tab(), PanelTab::Terminal);
        assert!(!cockpit.panel_collapsed());
    });
}

fn in_the_file(store: &Path, statement: &str) {
    let done = Command::new("/usr/bin/sqlite3")
        .arg(store)
        .arg(statement)
        .status()
        .unwrap();
    assert!(done.success());
}

#[gpui_kit::test]
fn a_history_that_could_not_be_read_is_read_the_next_time(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("usta.db");
    let harbor = project("harbor_app");
    let first = session(&harbor, "Biometric unlock", AgentStatus::Done);
    let other = session(&harbor, "Currency picker", AgentStatus::Idle);
    let said = trace(&first, TraceKind::Message, "Added the button").finished();
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(first.clone())),
        BusEvent::Session(Arc::new(other.clone())),
    ];
    let store = Arc::new(Store::open(&path).unwrap());
    store.record(&events).unwrap();
    store
        .record(&[BusEvent::Trace(Arc::new(said.clone()))])
        .unwrap();
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.use_store(store, cx));
    feed(&shell, cx, events);
    let shown = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit
                .state()
                .timeline(first.id)
                .is_some_and(|rows| rows.event(said.id).is_some())
        })
    };

    in_the_file(&path, "ALTER TABLE trace_events RENAME TO away");
    open_session(&shell, cx, first.id);
    frame(cx);
    assert!(!shown(cx));
    in_the_file(&path, "ALTER TABLE away RENAME TO trace_events");

    open_session(&shell, cx, other.id);
    open_session(&shell, cx, first.id);
    frame(cx);
    assert!(shown(cx));
}
