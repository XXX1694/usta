use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Program, Project, ProjectId};
use ade_services::Docker;
use ade_ui::cockpit::Cockpit;
use ade_ui::connections::{Around, Tools};
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};
use crate::support::{cockpit, feed, frame, open, session, use_plain_shell, wait_until};

const LISTED: &str = "Checking MCP server health…\n\
    linear: https://mcp.linear.app/mcp/readonly (HTTP) - ! Needs authentication\n\
    docs: https://docs.example/mcp?key=USTA_LEAK_1 (HTTP) - ✔ Connected\n\
    weather: https://api.example/USTA_LEAK_2 - ☂ Raining\n";

struct Desk {
    cockpit: Entity<Cockpit>,
    pretend: Pretend,
    project: ProjectId,
    root: PathBuf,
    _shell: Entity<Shell>,
    _room: TempDir,
}

fn desk(cx: &mut TestAppContext) -> (Desk, &mut VisualTestContext) {
    let room = TempDir::new().unwrap();
    let root = room.path().join("harbor");
    fs::create_dir_all(&root).unwrap();
    let pretend = Pretend::within(room.path());
    let claude = pretend
        .tool("claude")
        .on(&["mcp", "list"], Says::printed(LISTED))
        .ready();
    let github = pretend
        .tool("gh")
        .on(&["api", "user"], Says::printed("anya\n"))
        .ready();
    let docker = pretend
        .tool("docker")
        .on(&["ps"], Says::printed(""))
        .ready();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let project = Project::new("harbor_app", &root);
    let running = session(&project, "Uneven splits", AgentStatus::Idle);
    let events = vec![
        BusEvent::Project(Arc::new(project.clone())),
        BusEvent::Session(Arc::new(running)),
    ];
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| {
        let finds = move |_: &Around| Tools {
            claude: Some(Program::at(claude.clone())),
            github: Some(Program::at(github.clone())),
            gitlab: None,
            docker: Some(Docker::at(Program::at(docker.clone()))),
        };
        let connections = cockpit.connections().clone();
        connections.update(cx, |connections, _| connections.use_tools(Arc::new(finds)));
        cockpit.show_settings(cx);
    });
    frame(cx);
    let desk = Desk {
        cockpit,
        pretend,
        project: project.id,
        root,
        _shell: shell,
        _room: room,
    };
    (desk, cx)
}

fn label(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> String {
    let id = id.into();
    cx.update(|window, _| {
        let found = window.try_find(id);
        found
            .and_then(|it| it.label().map(ToOwned::to_owned))
            .unwrap_or_default()
    })
}

fn press(id: impl Into<ElementId>, cx: &mut VisualTestContext) {
    let id = id.into();
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

#[gpui_kit::test]
fn settings_ask_nobody_until_check_is_pressed(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    assert_eq!(label(ids::connection("GitHub"), cx), "GitHub, not checked");
    assert_eq!(label(ids::connection("Linear"), cx), "Linear, not checked");
    assert!(desk.pretend.lines().is_empty(), "opening asks nothing");

    press(ids::CONNECTIONS_CHECK, cx);
    wait_until(cx, "the answers", |cx| {
        frame(cx);
        desk.cockpit.read_with(cx, |cockpit, cx| {
            let connections = cockpit.connections().read(cx);
            connections.checked(desk.project).is_some() && !connections.is_looking()
        })
    });
    frame(cx);
    for (name, wanted) in [
        ("GitHub", "GitHub, anya, Connected"),
        ("GitLab", "GitLab, glab is not on this Mac"),
        ("Docker", "Docker, Running"),
        ("Linear", "Linear, Sign in needed, HTTP, mcp.linear.app"),
        ("Jira", "Jira, Not connected"),
        ("mcp-docs", "docs, Connected, HTTP, docs.example"),
    ] {
        assert_eq!(label(ids::connection(name), cx), wanted);
    }
    let strange = "weather: api.example - ☂ Raining";
    cx.update(|window, _| assert!(window.try_find(ids::connection(strange)).is_some()));
    let lists = desk.pretend.lines();
    let lists = lists.iter().filter(|line| line.starts_with("claude"));
    assert_eq!(lists.collect::<Vec<_>>(), ["claude mcp list"]);
    assert_eq!(fs::read_dir(&desk.root).unwrap().count(), 0);
}

#[gpui_kit::test]
fn a_connection_shows_its_whole_command_before_it_runs(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    press(ids::connection_way("Linear"), cx);
    let told = label(ids::QUESTION_TOLD, cx);
    assert!(told.contains("mcp add --transport http linear https://mcp.linear.app/mcp/readonly"));
    press(ids::QUESTION_OTHER, cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(told.as_str()));
    assert!(desk.pretend.lines().is_empty(), "nothing runs by itself");
}

#[gpui_kit::test]
fn sentry_is_not_connected_without_its_project(cx: &mut TestAppContext) {
    let (_desk, cx) = desk(cx);
    press(ids::connection_way("Sentry"), cx);
    cx.update(|window, cx| {
        window.click(ids::SENTRY_ORGANIZATION, cx);
        window.input("harbor", cx);
    });
    frame(cx);
    press(ids::QUESTION_ANSWER, cx);
    assert_eq!(
        label(ids::QUESTION_TOLD, cx),
        "",
        "it waits for the project"
    );
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    cx.update(|window, cx| {
        window.click(ids::SENTRY_PROJECT, cx);
        window.input("mobile", cx);
    });
    frame(cx);
    press(ids::QUESTION_ANSWER, cx);
    let told = label(ids::QUESTION_TOLD, cx);
    assert!(
        told.contains("https://mcp.sentry.dev/mcp/harbor/mobile "),
        "{told}"
    );
}

#[gpui_kit::test]
fn without_a_project_there_is_one_act_and_it_adds_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let stands = |id: &'static str, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(id).is_some())
    };
    assert!(stands(ids::ADD_A_PROJECT, cx));
    assert!(
        !stands(ids::CONNECTIONS_CHECK, cx),
        "there is nothing to check"
    );
}
