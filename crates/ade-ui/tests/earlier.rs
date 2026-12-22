#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project, SessionId, Store, TaskSession, time};
use ade_ui::Shell;
use ade_ui::cockpit::Cockpit;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::{cockpit, feed, frame, open, use_fake_agent};

const PROJECTS: usize = 9;

struct Stage {
    shell: Entity<Shell>,
    cockpit: Entity<Cockpit>,
    older: SessionId,
    _folder: tempfile::TempDir,
}

fn ended(project: &Project, hours: i64) -> TaskSession {
    let at = time::now() - chrono::Duration::hours(hours);
    let mut session = TaskSession::new("Old task", "Do it", project.root.clone())
        .with_project(project.id)
        .with_agent_status(AgentStatus::Done)
        .with_timestamps(at, at);
    session.agent_session = Some("6020c294-1a2b-4c3d-8e9f-001122334455".to_owned());
    session
}

fn stage(cx: &mut TestAppContext) -> (Stage, &mut VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    let store = Arc::new(Store::open(&folder.path().join("usta.db")).unwrap());
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let projects: Vec<Project> = (0..PROJECTS)
        .map(|at| Project::new(format!("project_{at}"), folder.path().join(at.to_string())))
        .collect();
    let older = ended(&projects[0], 600);
    store.upsert_project(&projects[0]).unwrap();
    store.upsert_session(&older).unwrap();
    let mut events = Vec::new();
    for (project, hours) in projects.iter().zip(1..) {
        std::fs::create_dir_all(&project.root).unwrap();
        events.push(BusEvent::Project(Arc::new(project.clone())));
        events.push(BusEvent::Session(Arc::new(ended(project, hours))));
    }
    feed(&shell, cx, events);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.use_store(store, cx);
        cockpit.toggle_earlier(projects[0].id, false, cx);
    });
    frame(cx);
    let known = cockpit.read_with(cx, |cockpit, _| {
        cockpit.state().session(older.id).is_none() && cockpit.known_session(older.id).is_some()
    });
    assert!(known);
    let stage = Stage {
        shell,
        cockpit,
        older: older.id,
        _folder: folder,
    };
    (stage, cx)
}

#[gpui_kit::test]
fn an_earlier_session_is_pinned_beside_many_projects(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    stage
        .cockpit
        .update(cx, |cockpit, cx| cockpit.toggle_pin(stage.older, cx));
    feed(&stage.shell, cx, Vec::new());
    stage.cockpit.read_with(cx, |cockpit, _| {
        assert!(cockpit.is_pinned(stage.older));
        assert!(cockpit.state().session(stage.older).is_some());
    });
}

#[gpui_kit::test]
fn an_earlier_session_is_resumed_beside_many_projects(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    cx.update(|window, cx| {
        stage.cockpit.update(cx, |cockpit, cx| {
            cockpit.resume_earlier(stage.older, window, cx);
        });
    });
    frame(cx);
    stage.cockpit.read_with(cx, |cockpit, cx| {
        let resumed = cockpit.state().session(stage.older).unwrap();
        assert!(resumed.is_active());
        let terminals = cockpit.terminals().read(cx);
        assert!(terminals.running_agent(stage.older, cx).is_some());
    });
}
