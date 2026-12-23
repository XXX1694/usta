#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::sync::Arc;

use ade_core::{
    AgentKind, AgentStatus, BusEvent, Effort, ModelChoice, PermissionMode, Project, SessionId,
    TaskSession,
};
use ade_ui::cockpit::{Availability, Choices, Cockpit};
use ade_ui::ids;
use ade_ui::terminals::{CliVersion, Preset};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::{agent_screen, cockpit, feed, frame, open, open_session, use_fake_agent, wait_until};

const LATEST: [(&str, &str); 2] = [
    ("ANTHROPIC_DEFAULT_OPUS_MODEL", "claude-opus-5-6"),
    ("ANTHROPIC_DEFAULT_SONNET_MODEL", "claude-sonnet-5-6"),
];

fn start(
    cockpit: &Entity<Cockpit>,
    folder: &Path,
    choices: Choices,
    cx: &mut VisualTestContext,
) -> SessionId {
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", folder), cx);
            cockpit.start_session(project, choices, window, cx)
        })
    });
    session.expect("the project exists, so the session starts")
}

fn known(cockpit: &Entity<Cockpit>, id: SessionId, cx: &mut VisualTestContext) -> TaskSession {
    cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    })
}

fn told(models: [&str; 2]) -> String {
    let values: Vec<String> = LATEST
        .iter()
        .zip(models)
        .map(|((name, _), model)| std::env::var(name).unwrap_or_else(|_| model.to_owned()))
        .collect();
    values.join(" ").trim().to_owned()
}

#[gpui_kit::test]
fn a_new_session_is_an_orchestrator_on_the_latest_opus_with_high_effort(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.terminals().update(cx, |terminals, _| {
            terminals.use_claude_version(CliVersion::parse("2.1.353 (Claude Code)"));
        });
    });

    let id = start(&cockpit, folder.path(), Choices::default(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });

    let line = agent.arguments();
    let wanted = "exec claude --permission-mode auto --model opus --effort high \
                  --append-system-prompt 'You orchestrate this session";
    assert!(line.contains(wanted), "{line}");
    assert_eq!(agent.models(), told(LATEST.map(|(_, model)| model)));
    let session = known(&cockpit, id, cx);
    assert!(session.orchestrates);
    assert_eq!(session.effort, Some(Effort::High));
    cx.update(|window, _| {
        assert_eq!(window.find(ids::COMPOSER_MODEL).label(), Some("Opus"));
    });
}

#[gpui_kit::test]
fn the_version_of_claude_code_is_asked_in_the_login_shell(cx: &mut TestAppContext) {
    use std::os::unix::fs::PermissionsExt;

    let folder = tempfile::tempdir().unwrap();
    let script = folder.path().join("login-shell");
    let answers = "#!/bin/sh\necho usta-has:claude\n\
                   echo 'usta-version:2.1.353 (Claude Code)'\necho usta-probe-finished\n";
    std::fs::write(&script, answers).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let cockpit = cockpit(&shell, cx);

    cockpit.update(cx, |cockpit, cx| {
        cockpit.terminals().update(cx, |terminals, _| {
            terminals.set_shell(script.to_string_lossy());
        });
        cockpit.check_readiness(cx);
    });
    wait_until(cx, "the answers of the login shell", |cx| {
        cockpit.read_with(cx, |cockpit, cx| {
            cockpit.availability(AgentKind::Claude) == Availability::Found
                && cockpit.terminals().read(cx).claude_version().is_some()
        })
    });

    cockpit.read_with(cx, |cockpit, cx| {
        assert_eq!(
            cockpit.terminals().read(cx).claude_version(),
            CliVersion::parse("2.1.353")
        );
        assert_eq!(
            cockpit.availability(AgentKind::Codex),
            Availability::Missing
        );
    });
}

#[gpui_kit::test]
fn only_claude_with_old_or_unknown_aliases_is_given_the_latest_models(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let choices = Choices::default();
    for (version, agent_kind, models) in [
        ("2.1.354 (Claude Code)", AgentKind::Claude, ["", ""]),
        ("2.1.353 (Claude Code)", AgentKind::Shell, ["", ""]),
        ("not a version", AgentKind::Shell, ["", ""]),
        (
            "not a version",
            AgentKind::Claude,
            ["claude-opus-5-6", "claude-sonnet-5-6"],
        ),
    ] {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.terminals().update(cx, |terminals, _| {
                terminals.use_claude_version(CliVersion::parse(version));
            });
        });
        let id = start(&cockpit, folder.path(), choices.of(agent_kind), cx);
        wait_until(cx, "the program to start", |cx| {
            agent_screen(&shell, id, cx).contains("ready")
        });
        assert_eq!(agent.session(), id.to_string());
        assert_eq!(agent.models(), told(models), "{version} {agent_kind:?}");
    }
}

#[gpui_kit::test]
fn starting_again_and_a_claude_tab_follow_what_the_session_uses_now(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let choices = Choices {
        orchestrates: false,
        model: ModelChoice::Haiku,
        ..Choices::default()
    };
    let id = start(&cockpit, folder.path(), choices, cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    assert!(agent.arguments().ends_with(" --model haiku --effort high"));

    let mut changed = known(&cockpit, id, cx);
    changed.model = Some("Sonnet 5.6".to_owned());
    changed.effort = Some(Effort::Low);
    let terminals = cockpit.read_with(cx, |cockpit, _| cockpit.terminals().clone());
    let tab = terminals.read_with(cx, |terminals, _| terminals.agent(id).unwrap().id);
    cx.update(|window, cx| {
        terminals.update(cx, |terminals, cx| {
            terminals.start_again(&changed, tab, window, cx);
        });
    });
    wait_until(cx, "the agent to start again", |_| {
        agent
            .arguments()
            .ends_with(" --model sonnet --effort low --fallback-model haiku")
    });

    changed.orchestrates = true;
    cx.update(|window, cx| {
        terminals.update(cx, |terminals, cx| {
            terminals.open_preset(&changed, Preset::ClaudeContinue, window, cx);
        });
    });
    wait_until(cx, "the second Claude Code to start", |_| {
        agent.arguments().ends_with(" --continue")
    });
    let line = agent.arguments();
    assert!(
        line.contains("--model sonnet --effort low --append-system-prompt 'You orchestrate"),
        "{line}"
    );
    assert_eq!(agent.session(), "", "only the agent tab is the session's");
}

#[gpui_kit::test]
fn a_resumed_orchestrator_is_told_its_model_effort_and_role_again(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    let agent = use_fake_agent(&shell, folder.path(), cx);
    let project = Project::new("harbor_app", folder.path());
    let conversation = "6020c294-1a2b-4c3d-8e9f-001122334455";
    let mut ended = TaskSession::new("Fix the login form", "", folder.path())
        .with_project(project.id)
        .with_agent(AgentKind::Claude)
        .with_permission_mode(PermissionMode::Plan)
        .with_agent_status(AgentStatus::Done)
        .with_model("Fable 5.2")
        .with_effort(Effort::Max)
        .orchestrating(true);
    ended.agent_session = Some(conversation.to_owned());
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(project)),
            BusEvent::Session(Arc::new(ended.clone())),
        ],
    );

    open_session(&shell, cx, ended.id);
    cx.update(|window, cx| window.click(ids::SESSION_RESUME, cx));
    wait_until(cx, "the conversation to be picked up", |cx| {
        agent_screen(&shell, ended.id, cx).contains("ready")
    });
    frame(cx);

    let line = agent.arguments();
    let settings = "exec claude --permission-mode plan --model fable --effort max \
                    --append-system-prompt 'You orchestrate this session";
    assert!(line.contains(settings), "{line}");
    assert!(
        line.ends_with(&format!("--resume {conversation}")),
        "{line}"
    );
}
