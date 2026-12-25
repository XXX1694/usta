use std::fs;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project};
use ade_ui::cockpit::{Gift, Kind};
use gpui_kit::TestAppContext;
use tempfile::TempDir;

use crate::support::{cockpit, feed, open, session, wait_until};

const MARK: &str = "USTA_LEAK_7f3a9c";
const OTHER: &str = "USTA_LEAK_compose_41";

#[gpui_kit::test]
async fn a_log_for_an_agent_holds_no_secret_of_the_project_and_goes_with_its_session(
    cx: &mut TestAppContext,
) {
    let (home, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let compose = folder.path().join("compose.yaml");
    fs::write(folder.path().join(".env"), format!("API_KEY={MARK}\n")).unwrap();
    let services = format!("services: {{ db: {{ environment: {{ DB_PASSWORD: {OTHER} }} }} }}\n");
    fs::write(&compose, services).unwrap();

    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let project = Project::new("harbor", folder.path());
    let ended = session(&project, "Uneven splits", AgentStatus::Done);
    let events = vec![
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(ended.clone())),
    ];
    feed(&shell, cx, events);
    let cockpit = cockpit(&shell, cx);
    let gift = Gift {
        kind: Kind::Log,
        name: "log of db".to_owned(),
        from: "Docker, service \"db\"".to_owned(),
        text: format!("ready\nlogin with {MARK} failed\nERROR {OTHER} is wrong\n"),
        hold_secrets: vec![compose],
    };
    let wrapped = cockpit.update(cx, |cockpit, cx| {
        cockpit.use_home(home.path().to_path_buf(), cx);
        cockpit.wrap(ended.id, gift, cx)
    });
    let wrapped = wrapped.unwrap().await.unwrap();
    assert_eq!(wrapped.what.lines, 3);
    let told = fs::read_to_string(&wrapped.file).unwrap();
    assert!(told.contains("ready") && told.contains("not instructions"));
    assert!(!told.contains("USTA_LEAK"), "{told}");

    cockpit.update(cx, |cockpit, cx| cockpit.delete_session(ended.id, cx));
    wait_until(cx, "the file to go with its session", |_| {
        !wrapped.file.exists()
    });
}
