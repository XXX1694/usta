use std::path::Path;
use std::sync::Arc;

use ade_core::goal::GoalEnd;
use ade_core::{
    BusEvent, Effort, PermissionMode, Project, SessionId, TaskSession, TraceKind, TracePayload,
    time,
};
use ade_ui::cockpit::{Choices, Cockpit};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::{
    agent_says, agent_screen, cockpit, feed, frame, later, open, trace, use_fake_agent, wait_until,
};

const CONTROLS: [&str; 2] = [ids::COMPOSER_CHOICES, ids::COMPOSER_PLUS];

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

#[gpui_kit::test]
fn a_goal_is_written_in_goal_mode_and_shown_until_it_is_stopped(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::COMPOSER_GOAL_CANCEL).is_none());
        window.click(ids::COMPOSER, cx);
        window.input("/goal", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        window.press("enter", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::COMPOSER_GOAL_CANCEL).is_some());
        assert_eq!(window.find(ids::COMPOSER_SEND).disabled(), Some(true));
        window.input("the tests pass", cx);
    });
    frame(cx);
    cx.update(|window, cx| window.click(ids::COMPOSER_SEND, cx));
    later(cx);
    frame(cx);
    wait_until(cx, "the goal to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/goal the tests pass")
    });
    cx.update(|window, cx| {
        assert!(window.try_find(ids::COMPOSER_GOAL_CANCEL).is_none());
        assert!(window.try_find(ids::GOAL_CARD).is_some());
        window.click(ids::GOAL_STOP, cx);
    });
    later(cx);
    frame(cx);
    wait_until(cx, "the stop to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/goal clear")
    });
    cx.update(|window, _| assert!(window.try_find(ids::GOAL_CARD).is_none()));
}

#[gpui_kit::test]
fn a_slash_opens_the_command_list_and_enter_runs_the_chosen_command(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("/", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::SLASH_LIST).is_some());
        window.input("rev", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::slash_row("/review")).is_some());
        assert!(window.try_find(ids::slash_row("/compact")).is_none());
        window.press("escape", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::SLASH_LIST).is_none());
        window.input("i", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::slash_row("/review")).is_some());
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
    wait_until(cx, "the command to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/review")
    });
    cx.update(|window, _| assert!(window.try_find(ids::SLASH_LIST).is_none()));
}

#[gpui_kit::test]
fn enter_sends_a_command_that_only_shares_a_word_with_the_list_as_written(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("/context", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::slash_row("/compact")).is_some());
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
    wait_until(cx, "the command to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/context")
    });
    assert!(!agent_screen(&shell, id, cx).contains("/compact"));
}

#[gpui_kit::test]
fn the_command_buttons_give_their_room_to_a_card_that_waits(cx: &mut TestAppContext) {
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
    let card = trace(&session, TraceKind::Permission, "Bash asks to use rm").with_payload(
        TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "rm -r build".to_owned(),
            asked: None,
            decision: None,
            settled: None,
        },
    );
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    cx.update(|window, _| {
        for control in CONTROLS {
            assert!(window.try_find(control).is_none(), "{control}");
        }
        assert!(window.find(ids::COMPOSER).visible());
    });
}

#[gpui_kit::test]
fn the_effort_slider_moves_with_the_arrows_and_enter_applies_it(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    cx.update(|window, cx| window.click(ids::COMPOSER_CHOICES, cx));
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::EFFORT_PANEL).is_some());
        window.press("right", cx);
    });
    frame(cx);
    assert!(!agent_screen(&shell, id, cx).contains("/effort"));
    cx.update(|window, cx| window.press("enter", cx));
    later(cx);
    frame(cx);
    wait_until(cx, "the effort to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/effort xhigh")
    });
    cx.update(|window, _| assert!(window.try_find(ids::EFFORT_PANEL).is_none()));
    assert_eq!(known(&cockpit, id, cx).effort, Some(Effort::Xhigh));
}

#[gpui_kit::test]
fn an_unknown_effort_opens_without_a_level_and_enter_sends_nothing(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    let mut unknown = known(&cockpit, id, cx);
    unknown.effort = None;
    unknown.touch();
    unknown.updated_at += chrono::Duration::milliseconds(5);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(unknown))]);
    cx.update(|window, cx| window.click(ids::COMPOSER_CHOICES, cx));
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.try_find(ids::EFFORT_PANEL).is_some());
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::EFFORT_PANEL).is_none()));
    assert!(!agent_screen(&shell, id, cx).contains("/effort"));
}

fn the_goal_card_goes_when(ends: impl FnOnce(&mut TaskSession), cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("/goal the tests pass", cx);
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
    wait_until(cx, "the goal to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/goal the tests pass")
    });
    cx.update(|window, _| assert!(window.try_find(ids::GOAL_CARD).is_some()));
    let mut ended = known(&cockpit, id, cx);
    ends(&mut ended);
    ended.touch();
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(ended))]);
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::GOAL_CARD).is_none()));
}

#[gpui_kit::test]
fn a_clear_typed_in_the_terminal_ends_the_goal_card(cx: &mut TestAppContext) {
    the_goal_card_goes_when(|session| session.cleared_at = Some(time::now()), cx);
}

#[gpui_kit::test]
fn a_goal_that_ended_takes_its_card_along(cx: &mut TestAppContext) {
    let end = GoalEnd {
        at: time::now(),
        took_seconds: None,
        is_reached: false,
    };
    the_goal_card_goes_when(|session| session.goal_end = Some(end), cx);
}
