#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use ade_core::{AgentStatus, BusEvent, BusRecv, EventBus, GateStatus, Project, Store, TaskSession};
use ade_ui::storage;
use tokio::runtime::Handle;

async fn stored(path: &std::path::Path, projects: usize, sessions: usize) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let store = Store::open(path).unwrap();
        if store.projects().unwrap().len() == projects
            && store.sessions().unwrap().len() == sessions
        {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the recorder did not write in time"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn projects_and_sessions_come_back_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("nested").join("usta.db");

    let first = EventBus::new(64);
    storage::start(&Handle::current(), first.clone(), path.clone())
        .await
        .unwrap()
        .unwrap();
    let harbor = Project::new("harbor_app", "/work/harbor_app").with_position(1);
    let ledger = Project::new("ledger_api", "/work/ledger_api").with_position(0);
    let running = TaskSession::new("Biometric unlock", "", "/work/harbor_app")
        .with_project(harbor.id)
        .with_agent_status(AgentStatus::Working);
    let finished = TaskSession::new("Currency picker", "", "/work/harbor_app")
        .with_project(harbor.id)
        .with_agent_status(AgentStatus::Failed);
    first.publish_project(harbor.clone());
    first.publish_project(ledger.clone());
    first.publish_session(running.clone());
    first.publish_session(finished.clone());
    stored(&path, 2, 2).await;

    let second = EventBus::new(64);
    let mut restored = second.subscribe();
    storage::start(&Handle::current(), second.clone(), path.clone())
        .await
        .unwrap()
        .unwrap();
    let mut projects = Vec::new();
    let mut sessions = Vec::new();
    while let Some(BusRecv::Event(event)) = restored.try_recv() {
        match event {
            BusEvent::Project(project) => projects.push(project),
            BusEvent::Session(session) => sessions.push(session),
            other => panic!("unexpected event on restore: {other:?}"),
        }
    }
    let order: Vec<&str> = projects
        .iter()
        .map(|project| project.name.as_str())
        .collect();
    assert_eq!(order, ["ledger_api", "harbor_app"]);
    assert_eq!(sessions.len(), 2);
    let was_running = sessions
        .iter()
        .find(|session| session.id == running.id)
        .unwrap();
    assert_eq!(was_running.agent_status, AgentStatus::Done);
    assert_eq!(
        was_running.activity.as_deref(),
        Some("Ended when Usta quit")
    );
    let was_finished = sessions
        .iter()
        .find(|session| session.id == finished.id)
        .unwrap();
    assert_eq!(was_finished.agent_status, AgentStatus::Failed);

    second.publish_project_removed(harbor.id);
    stored(&path, 1, 0).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_store_that_cannot_be_opened_is_an_error_not_a_crash() {
    let folder = tempfile::tempdir().unwrap();
    let blocker = folder.path().join("file");
    std::fs::write(&blocker, "not a folder").unwrap();
    let path = blocker.join("usta.db");
    let outcome = storage::start(&Handle::current(), EventBus::new(8), path)
        .await
        .unwrap();
    assert!(outcome.is_err());
}

#[test]
fn checks_that_ran_when_usta_quit_do_not_run_after_the_restart() {
    let store = Store::open_in_memory().unwrap();
    let stored = [
        (AgentStatus::Working, GateStatus::Running),
        (AgentStatus::Done, GateStatus::Running),
        (AgentStatus::Failed, GateStatus::Failed),
        (AgentStatus::Done, GateStatus::Passed),
    ]
    .map(|(status, gate)| {
        TaskSession::new("Biometric unlock", "", "/work/harbor_app")
            .with_agent_status(status)
            .with_gate_status(gate)
    });
    let events: Vec<BusEvent> = stored
        .iter()
        .map(|session| BusEvent::Session(session.clone().into()))
        .collect();
    store.record(&events).unwrap();
    let bus = EventBus::new(16);
    let mut restored = bus.subscribe();

    storage::restore(&store, &bus).unwrap();

    let mut gates = std::collections::HashMap::new();
    while let Some(BusRecv::Event(event)) = restored.try_recv() {
        if let BusEvent::Session(session) = event {
            gates.insert(session.id, session.gate_status);
        }
    }
    let found = stored.map(|session| gates[&session.id]);
    assert_eq!(
        found,
        [
            GateStatus::NotRun,
            GateStatus::NotRun,
            GateStatus::Failed,
            GateStatus::Passed,
        ]
    );
}
