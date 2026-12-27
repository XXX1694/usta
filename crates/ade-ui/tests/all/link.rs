use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, PermissionDecision, PermissionMode, Project, SessionId, TaskSession, TraceKind,
    TracePayload,
};
use ade_ui::cockpit::{Choices, Cockpit, Link, SendBlock};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::wakeups::pass;
use crate::support::{
    agent_says, agent_screen, cockpit, feed, frame, later, open, trace, use_fake_agent, wait_until,
};

const PRESS: &str = "^[[Z";
const ARRIVED: usize = 40;

fn start(cockpit: &Entity<Cockpit>, folder: &Path, cx: &mut VisualTestContext) -> SessionId {
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", folder), cx);
            cockpit.start_session(
                project,
                Choices::default().with_mode(PermissionMode::Default),
                window,
                cx,
            )
        })
    });
    session.expect("the project exists, so the session starts")
}

fn known(cockpit: &Entity<Cockpit>, id: SessionId, cx: &mut VisualTestContext) -> TaskSession {
    cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    })
}

fn permission(session: &TaskSession, decision: Option<PermissionDecision>) -> TracePayload {
    let _ = session;
    TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: "Bash".to_owned(),
        detail: "rm -r build".to_owned(),
        asked: None,
        decision,
        settled: None,
    }
}

#[gpui_kit::test]
fn nothing_is_typed_into_the_agent_while_a_card_waits(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    let session = known(&cockpit, id, cx);
    let card = trace(
        &session,
        TraceKind::Permission,
        "Bash asks to use rm -r build",
    )
    .with_payload(permission(&session, None));
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(card.clone()))]);

    cx.update(|window, cx| {
        assert!(window.try_find(ids::COMPOSER_SEND).is_none());
        assert!(window.try_find(ids::COMPOSER_CHOICES).is_none());
        window.click(ids::COMPOSER, cx);
        window.input("yes please", cx);
        window.press("enter", cx);
    });
    let (block, sent) = cockpit.update(cx, |cockpit, cx| {
        let block = cockpit.send_block(cx);
        let sent = cockpit.send_prompt("go on", cx);
        cockpit.switch_mode(id, PermissionMode::AcceptEdits, cx);
        (block, sent)
    });
    assert_eq!((block, sent), (Some(SendBlock::CardOpen), false));
    later(cx);
    frame(cx);
    let screen = agent_screen(&shell, id, cx);
    assert!(!screen.contains("yes please"), "{screen}");
    assert!(!screen.contains("go on"), "{screen}");
    assert!(!screen.contains(PRESS), "{screen}");
    assert_eq!(
        known(&cockpit, id, cx).permission_mode,
        PermissionMode::Default
    );

    let decided = card.with_payload(permission(&session, Some(PermissionDecision::AllowOnce)));
    feed(
        &shell,
        cx,
        vec![BusEvent::Trace(Arc::new(decided.finished()))],
    );
    cx.update(|window, _| {
        assert_ne!(window.find(ids::COMPOSER_SEND).disabled(), Some(true));
        assert_ne!(window.find(ids::COMPOSER_CHOICES).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn an_account_without_auto_is_learned_from_the_mode_claude_code_reports(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Plan);
    let offered = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| cockpit.offered_modes(PermissionMode::Plan))
    };
    assert!(!offered(cx).contains(&PermissionMode::Auto));

    cockpit.update(cx, |cockpit, cx| {
        cockpit.switch_mode(id, PermissionMode::Default, cx);
    });
    wait_until(cx, "two presses for the long cycle", |cx| {
        agent_screen(&shell, id, cx).contains(&PRESS.repeat(2))
    });
    let asked = known(&cockpit, id, cx);
    assert_eq!(
        (asked.permission_mode, asked.agent_mode),
        (PermissionMode::Default, None)
    );

    agent_says(&shell, cx, id, PermissionMode::AcceptEdits);
    wait_until(cx, "two more presses along the short cycle", |cx| {
        agent_screen(&shell, id, cx).contains(&PRESS.repeat(4))
    });
    assert_eq!(
        known(&cockpit, id, cx).permission_mode,
        PermissionMode::Default
    );

    agent_says(&shell, cx, id, PermissionMode::Default);
    later(cx);
    frame(cx);
    assert!(!agent_screen(&shell, id, cx).contains(&PRESS.repeat(5)));
    assert!(!offered(cx).contains(&PermissionMode::Auto));

    agent_says(&shell, cx, id, PermissionMode::Auto);
    assert!(offered(cx).contains(&PermissionMode::Auto));
}

#[gpui_kit::test]
fn a_claude_code_that_sends_nothing_is_called_silent(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    let link = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.agent_link(cockpit.state().session(id).unwrap())
        })
    };
    assert_eq!(link(cx), Link::Starting);
    let block = cockpit.read_with(cx, |cockpit, cx| cockpit.send_block(cx));
    assert_eq!(block, Some(SendBlock::NotHeard));

    cx.executor().advance_clock(Duration::from_secs(9));
    frame(cx);
    assert_eq!(link(cx), Link::Silent);
    let session = known(&cockpit, id, cx);
    let said = trace(&session, TraceKind::Message, "An earlier answer").finished();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(said))]);
    cx.update(|window, cx| {
        assert!(window.find(ids::SESSION_NOTICE).visible());
        window.click(ids::COMPOSER, cx);
        window.input("add a price field", cx);
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
    let screen = agent_screen(&shell, id, cx);
    assert!(!screen.contains("add a price field"), "{screen}");
    cx.update(|window, _| {
        assert!(window.find(ids::queued(id, 0)).visible());
        assert!(window.try_find(ids::QUEUE_SEND).is_none());
    });

    agent_says(&shell, cx, id, PermissionMode::Default);
    assert_eq!(link(cx), Link::Heard);
    wait_until(cx, "the message to go by itself", |cx| {
        agent_screen(&shell, id, cx).contains("add a price field")
    });
    cx.update(|window, _| {
        assert!(window.try_find(ids::SESSION_NOTICE).is_none());
        assert!(window.try_find(ids::queued(id, 0)).is_none());
    });
}

#[gpui_kit::test]
fn a_question_without_choices_only_points_to_the_terminal(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    let session = known(&cockpit, id, cx);
    let card = trace(&session, TraceKind::Question, "Which stores?").with_payload(
        TracePayload::Question {
            request_id: "question-1-0".to_owned(),
            question: "Which stores?".to_owned(),
            options: Vec::new(),
            several: None,
            answer: None,
            about: Vec::new(),
            settled: None,
        },
    );
    let card_id = card.id;
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    pass(ARRIVED, cx);
    cx.update(|window, _| {
        assert!(window.find(ids::question_action(card_id, "skip")).visible());
        assert!(
            window
                .try_find(ids::question_action(card_id, "continue"))
                .is_none()
        );
    });
}
