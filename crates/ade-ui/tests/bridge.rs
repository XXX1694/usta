#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::sync::Arc;

use ade_bridge::{Forwarder, Health, Installer};
use ade_core::{
    AgentKind, AgentStatus, BusEvent, EventBus, PermissionMode, Project, SessionId, TaskSession,
    UserReply,
};
use ade_ui::cockpit::{Choices, Cockpit, PanelTab};
use ade_ui::ids;
use ade_ui::terminals::Preset;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::{
    agent_says, agent_screen, cockpit, feed, frame, later, next_reply, open, open_on,
    use_fake_agent, wait_until,
};

fn installer(home: &Path) -> Installer {
    Installer::new(Forwarder::at(home))
}

fn start(
    cockpit: &Entity<Cockpit>,
    folder: &Path,
    agent: AgentKind,
    cx: &mut VisualTestContext,
) -> SessionId {
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", folder), cx);
            cockpit.start_session(
                project,
                Choices::default()
                    .of(agent)
                    .with_mode(PermissionMode::Default),
                window,
                cx,
            )
        })
    });
    session.expect("the project exists, so the session starts")
}

#[gpui_kit::test]
fn adding_a_project_installs_the_hooks_and_removing_it_takes_them_out(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let settings = Installer::settings_path(folder.path());
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_hooks(installer(home.path()), cx)
    });

    let project = cockpit.update(cx, |cockpit, cx| {
        cockpit.register_project(Project::new("harbor_app", folder.path()), cx)
    });
    wait_until(cx, "the hooks to be installed", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.hook_health(project) == Some(Health::Installed)
        })
    });
    let written = std::fs::read_to_string(&settings).unwrap();
    assert!(written.contains("usta-hook"));
    assert!(written.contains("PermissionRequest"));

    cockpit.update(cx, |cockpit, cx| cockpit.remove_project(project, cx));
    wait_until(cx, "the hooks to be removed", |_| !settings.exists());
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.hook_health(project), None)
    });
}

#[gpui_kit::test]
fn a_project_from_an_earlier_run_is_only_looked_at_until_the_user_asks(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let settings = Installer::settings_path(folder.path());
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_hooks(installer(home.path()), cx)
    });
    let known = Project::new("harbor_app", folder.path());
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(known.clone()))]);
    wait_until(cx, "the hooks to be looked at", |cx| {
        cockpit.read_with(cx, |cockpit, _| cockpit.hook_health(known.id).is_some())
    });
    cockpit.read_with(cx, |cockpit, _| {
        assert_eq!(cockpit.hook_health(known.id), Some(Health::Missing));
    });
    assert!(!settings.exists());

    cockpit.update(cx, |cockpit, cx| cockpit.install_hooks(known.id, cx));
    wait_until(cx, "the hooks to be installed", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.hook_health(known.id) == Some(Health::Installed)
        })
    });
    assert!(settings.exists());
}

#[gpui_kit::test]
fn the_composer_types_into_the_agent_and_the_terminal_knows_its_session(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let session = start(&cockpit, folder.path(), AgentKind::Claude, cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, session, cx).contains("ready")
    });
    assert_eq!(agent.session(), session.to_string());
    assert!(
        agent
            .arguments()
            .contains("exec claude --permission-mode default --model opus --effort high"),
        "{}",
        agent.arguments()
    );
    frame(cx);
    cx.update(|window, _| {
        assert!(window.find(ids::SESSION_STARTING).visible());
        assert_eq!(window.find(ids::COMPOSER_MODEL).disabled(), Some(true));
    });
    agent_says(&shell, cx, session, PermissionMode::Default);
    cx.update(|window, _| {
        assert_ne!(window.find(ids::COMPOSER_SEND).disabled(), Some(true));
        assert!(window.find(ids::SESSION_BLANK).visible());
        assert!(window.try_find(ids::SESSION_STARTING).is_none());
        assert!(window.try_find(ids::SESSION_OPEN_TERMINAL).is_none());
    });

    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("fix the login form", cx);
        window.press("enter", cx);
    });
    wait_until(cx, "the prompt to reach the agent", |cx| {
        later(cx);
        agent_screen(&shell, session, cx).contains("fix the login form^M")
    });
    let left = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(left, "");

    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("/compact", cx);
        window.click(ids::COMPOSER_SEND, cx);
    });
    wait_until(cx, "the slash command to reach the agent", |cx| {
        later(cx);
        agent_screen(&shell, session, cx).contains("/compact^M")
    });
}

#[gpui_kit::test]
fn picking_a_mode_presses_shift_tab_as_many_times_as_the_cycle_needs(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let mut heard = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let session = start(&cockpit, folder.path(), AgentKind::Claude, cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, session, cx).contains("ready")
    });
    agent_says(&shell, cx, session, PermissionMode::Default);
    while heard.try_recv().is_some() {}

    cockpit.update(cx, |cockpit, cx| {
        cockpit.switch_mode(session, PermissionMode::Plan, cx);
    });
    assert_eq!(
        next_reply(&mut heard),
        UserReply::PermissionMode {
            session_id: session,
            mode: PermissionMode::Plan
        }
    );
    wait_until(cx, "the keys to reach the agent", |cx| {
        agent_screen(&shell, session, cx).contains("^[[Z^[[Z")
    });
    assert!(!agent_screen(&shell, session, cx).contains("^[[Z^[[Z^[[Z"));
    cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().session(session).unwrap();
        assert_eq!(known.permission_mode, PermissionMode::Plan);
    });
}

#[gpui_kit::test]
fn an_ended_conversation_is_resumed_by_its_claude_code_id(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let project = Project::new("harbor_app", folder.path());
    let conversation = "6020c294-1a2b-4c3d-8e9f-001122334455";
    let mut ended = TaskSession::new("Fix the login form", "", folder.path())
        .with_project(project.id)
        .with_agent(AgentKind::Claude)
        .with_agent_status(AgentStatus::Done);
    ended.agent_session = Some(conversation.to_owned());
    let mut fresh = ended.clone();
    fresh.id = SessionId::new();
    fresh.agent_session = None;
    fresh.updated_at = ended.updated_at - std::time::Duration::from_secs(60);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(project.clone())),
            BusEvent::Session(Arc::new(ended.clone())),
            BusEvent::Session(Arc::new(fresh.clone())),
        ],
    );
    cockpit.read_with(cx, |cockpit, cx| {
        assert!(cockpit.can_resume(ended.id, cx));
        assert!(!cockpit.can_resume(fresh.id, cx));
    });
    cx.update(|window, cx| window.hover(ids::home_project(project.id), cx));
    support::frame(cx);
    cx.update(|window, _| {
        assert!(window.find(ids::home_resume(ended.id)).visible());
    });

    support::open_session(&shell, cx, ended.id);
    cx.update(|window, cx| window.click(ids::SESSION_RESUME, cx));
    wait_until(cx, "the conversation to be picked up", |cx| {
        agent_screen(&shell, ended.id, cx).contains("ready")
    });
    assert_eq!(agent.session(), ended.id.to_string());
    assert!(
        agent.arguments().ends_with(&format!(
            "exec claude --permission-mode auto --resume {conversation}"
        )),
        "{}",
        agent.arguments()
    );
    cockpit.read_with(cx, |cockpit, cx| {
        let known = cockpit.state().session(ended.id).unwrap();
        assert_eq!(known.agent_status, AgentStatus::Idle);
        assert_eq!(cockpit.panel_tab(), PanelTab::Changes, "it stays as it was");
        assert!(!cockpit.can_resume(ended.id, cx));
        assert_eq!(cockpit.terminals().read(cx).tabs(ended.id).len(), 1);
    });
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::SESSION_RESUME).is_none()));
}

#[gpui_kit::test]
fn a_session_without_hooks_says_so_and_offers_to_install_them(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let bus = EventBus::new(256);
    let (shell, cx) = open_on(cx, &bus);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let known = Project::new("harbor_app", folder.path());
    feed(&shell, cx, vec![BusEvent::Project(Arc::new(known.clone()))]);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_hooks(installer(home.path()), cx)
    });
    let session = cx
        .update(|window, cx| {
            cockpit.update(cx, |cockpit, cx| {
                cockpit.start_session(
                    known.id,
                    Choices::default().with_mode(PermissionMode::Default),
                    window,
                    cx,
                )
            })
        })
        .unwrap();
    wait_until(cx, "the missing hooks to be noticed", |cx| {
        cx.update(|window, _| window.try_find(ids::SESSION_INSTALL_HOOKS).is_some())
    });
    cx.update(|window, cx| window.click(ids::SESSION_INSTALL_HOOKS, cx));
    wait_until(cx, "the hooks to be installed", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.hook_health(known.id) == Some(Health::Installed)
        })
    });
    frame(cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::SESSION_INSTALL_HOOKS).is_none());
        assert!(window.find(ids::SESSION_STARTING).visible());
    });
    let _ = session;
}

#[gpui_kit::test]
fn only_the_agent_tab_carries_the_session(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let session = start(&cockpit, folder.path(), AgentKind::Claude, cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, session, cx).contains("ready")
    });
    assert_eq!(agent.session(), session.to_string());

    let terminals = cockpit.read_with(cx, |cockpit, _| cockpit.terminals().clone());
    let opened = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(session).unwrap())
    });
    cx.update(|window, cx| {
        terminals.update(cx, |terminals, cx| {
            terminals.open_preset(&opened, Preset::Claude, window, cx)
        })
    });
    wait_until(cx, "the second Claude Code to start", |cx| {
        frame(cx);
        agent.arguments().contains("exec claude")
            && terminals.read_with(cx, |terminals, cx| {
                let tab = terminals.active(session);
                tab.and_then(|tab| tab.view.read(cx).screen_text())
                    .is_some_and(|screen| screen.contains("ready"))
            })
    });
    assert_eq!(agent.session(), "");
}
