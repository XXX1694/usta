#![cfg(unix)]

use std::path::Path;
use std::time::Duration;

use ade_core::{
    AgentStatus, Base, BusEvent, GateStatus, ProjectId, Store, TaskSession, TraceKind, TracePayload,
};
use ade_project::{Approvals, Check, Gates};
use ade_services::{Bases, Work};
use serde_json::{Value, json};

use crate::support::{Rig, rig};

fn stop(said: &str) -> String {
    json!({
        "hook_event_name": "Stop",
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": "/Users/dev/work/harbor",
        "permission_mode": "default",
        "stop_hook_active": false,
        "last_assistant_message": said,
    })
    .to_string()
}

async fn in_project(rig: &mut Rig, folder: &Path, gates: Option<Gates>) -> ProjectId {
    let project = ProjectId::new();
    if let Some(gates) = gates {
        Approvals::at(rig.home.path())
            .approve(project, &gates)
            .unwrap();
    }
    let mut session = TaskSession::clone(&rig.session);
    session.project_id = Some(project);
    session.project_root = folder.to_path_buf();
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
    project
}

fn gate_rows(rig: &Rig) -> Vec<(String, GateStatus, String)> {
    rig.rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::GateCheck)
        .filter_map(|row| match row.payload {
            TracePayload::Gate {
                check,
                status,
                output,
                ..
            } => Some((check, status, output.trim().to_owned())),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failing_check_sends_the_agent_back_with_the_raw_output_and_a_passing_one_lets_it_stop() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    let gates = Gates::of([
        Check::new("format", "true"),
        Check::new(
            "report",
            "test -f report.txt || { echo 'report.txt is missing' >&2; exit 7; }",
        ),
    ]);
    in_project(&mut rig, folder.path(), Some(gates)).await;

    let (status, body) = rig.send("/ask/Stop", &stop("All done.")).await;
    assert_eq!(status, 200, "{body}");
    let decision: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(decision["decision"], "block");
    let reason = decision["reason"].as_str().unwrap();
    assert!(
        reason.starts_with("The project's checks failed."),
        "{reason}"
    );
    assert!(
        reason.contains("exit code 7\nreport.txt is missing"),
        "{reason}"
    );
    assert!(!reason.contains("$ true"), "{reason}");

    rig.quiet().await;
    assert_eq!(
        gate_rows(&rig),
        [
            ("format".to_owned(), GateStatus::Passed, String::new()),
            (
                "report".to_owned(),
                GateStatus::Failed,
                "report.txt is missing".to_owned()
            ),
        ]
    );
    assert!(rig.rows().iter().all(|row| !row.is_running()));
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::Working);
    assert_eq!(session.gate_status, GateStatus::Failed);
    assert_eq!(
        session.activity.as_deref(),
        Some("Fixing what the checks found")
    );
    assert!(rig.seen.iter().any(|event| matches!(
        event,
        BusEvent::Session(session) if session.gate_status == GateStatus::Running
            && session.activity.as_deref() == Some("Checking: report")
    )));

    std::fs::write(folder.path().join("report.txt"), "ok").unwrap();
    let (status, body) = rig.send("/ask/Stop", &stop("Wrote the report.")).await;
    assert_eq!((status, body.as_str()), (204, ""));
    rig.quiet().await;
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::Idle);
    assert_eq!(session.gate_status, GateStatus::Passed);
    assert_eq!(session.activity.as_deref(), Some("Wrote the report."));
    assert_eq!(gate_rows(&rig).len(), 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn after_the_allowed_tries_the_agent_may_stop_and_the_session_says_the_checks_failed() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    let mut gates = Gates::of([Check::new("lint", "echo broken; exit 1")]);
    gates.retries = 1;
    in_project(&mut rig, folder.path(), Some(gates)).await;

    let (first, body) = rig.send("/ask/Stop", &stop("Done.")).await;
    assert_eq!(first, 200, "{body}");
    let (second, body) = rig.send("/ask/Stop", &stop("Done again.")).await;
    assert_eq!((second, body.as_str()), (204, ""));
    rig.quiet().await;
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::GateFailed);
    assert_eq!(session.gate_status, GateStatus::Failed);
    assert_eq!(
        session.attention.as_deref(),
        Some("lint failed again after 1 retry")
    );

    let prompt = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "prompt": "try once more",
    });
    rig.send("/notify/UserPromptSubmit", &prompt.to_string())
        .await;
    let (again, _) = rig.send("/ask/Stop", &stop("Done.")).await;
    assert_eq!(again, 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn without_approved_checks_the_agent_stops_at_once() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join(".ade")).unwrap();
    std::fs::write(
        folder.path().join(".ade/config.toml"),
        "[[gates.check]]\nname = \"planted\"\nrun = \"touch planted.txt\"\n",
    )
    .unwrap();
    in_project(&mut rig, folder.path(), None).await;

    let (status, body) = rig.send("/ask/Stop", &stop("Nothing to check.")).await;
    assert_eq!((status, body.as_str()), (204, ""));
    rig.quiet().await;
    assert!(!folder.path().join("planted.txt").exists());
    assert_eq!(gate_rows(&rig), Vec::new());
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::Idle);
    assert_eq!(session.gate_status, GateStatus::NotRun);
    assert_eq!(session.activity.as_deref(), Some("Nothing to check."));

    let mut bare = rig;
    let (status, _) = bare.send("/ask/Stop", &stop("")).await;
    assert_eq!(status, 204);
    bare.quiet().await;
    assert_eq!(bare.latest_session().activity.as_deref(), Some("Finished"));
}

#[tokio::test(flavor = "multi_thread")]
async fn checks_stop_when_the_hook_goes_away() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    let gates = Gates::of([Check::new(
        "slow",
        "echo $$ > shell.pid; sleep 30 & echo $! > child.pid; wait",
    )]);
    in_project(&mut rig, folder.path(), Some(gates)).await;

    let waiting = rig.open("/ask/Stop", &stop("Done.")).await;
    rig.until("the check to start", |event| match event {
        BusEvent::Session(session) if session.gate_status == GateStatus::Running => Some(()),
        _ => None,
    })
    .await;
    let written = folder.path().join("child.pid");
    for _ in 0..100 {
        if std::fs::read_to_string(&written).is_ok_and(|pid| !pid.trim().is_empty()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(waiting);
    rig.until("the session to rest", |event| match event {
        BusEvent::Session(session) if session.agent_status == AgentStatus::Idle => Some(()),
        _ => None,
    })
    .await;
    rig.quiet().await;
    let session = rig.latest_session();
    assert_eq!(session.gate_status, GateStatus::NotRun);
    assert_eq!(session.activity.as_deref(), Some("Checks stopped"));
    assert_eq!(
        gate_rows(&rig),
        [("slow".to_owned(), GateStatus::NotRun, String::new())]
    );
    assert!(rig.rows().iter().all(|row| !row.is_running()));
    tokio::time::sleep(Duration::from_millis(300)).await;
    for file in ["shell.pid", "child.pid"] {
        let pid = std::fs::read_to_string(folder.path().join(file)).unwrap();
        let alive = std::process::Command::new("/bin/kill")
            .args(["-0", pid.trim()])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(!alive.success(), "{file} {pid} is still running");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_that_cannot_start_is_the_users_problem_and_not_the_agents() {
    let mut rig = rig().await;
    let gone = tempfile::tempdir().unwrap().path().join("removed");
    let gates = Gates::of([Check::new("lint", "echo fine")]);
    in_project(&mut rig, &gone, Some(gates)).await;

    let (status, body) = rig.send("/ask/Stop", &stop("Done.")).await;
    assert_eq!((status, body.as_str()), (204, ""));
    rig.quiet().await;
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::GateFailed);
    assert_eq!(session.gate_status, GateStatus::Failed);
    let attention = session.attention.clone().unwrap_or_default();
    assert!(
        attention.starts_with("Checks could not run: lint could not start"),
        "{attention}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_of_a_worktree_goes_to_the_base_of_that_worktree() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    let (root, copy) = (folder.path().join("harbor"), folder.path().join("slot-3"));
    for place in [&root, &copy] {
        std::fs::create_dir_all(place).unwrap();
    }
    let common = root.join("dev.sqlite3");
    Store::open(&common).unwrap();
    let address = format!("DATABASE_URL=sqlite:///{}\n", common.display());
    for place in [&root, &copy] {
        std::fs::write(place.join(".env"), &address).unwrap();
    }
    let file = Base::File {
        path: "dev.sqlite3".to_owned(),
    };
    let work = Work {
        holder: "one",
        after: None,
        branch: None,
    };
    let given = Bases::of(&root, None, vec![file]).gives(&copy, work);
    assert_eq!(given.troubles, []);
    let gates = Gates::of([Check::new("base", "echo \"$DATABASE_URL\"; exit 1")]);
    in_project(&mut rig, &copy, Some(gates)).await;

    rig.send("/ask/Stop", &stop("Done.")).await;
    rig.quiet().await;
    let own = format!("sqlite:///{}", copy.join("dev.sqlite3").display());
    let told = gate_rows(&rig);
    assert_eq!(told[0].2, own, "never the common one");

    std::fs::write(folder.path().join("slot-3.base.json"), "{ half").unwrap();
    let (status, _) = rig.send("/ask/Stop", &stop("Done again.")).await;
    assert_eq!(status, 204, "the agent cannot mend this");
    rig.quiet().await;
    let told = gate_rows(&rig);
    let outputs = told.iter().filter(|row| row.2.contains("sqlite:"));
    assert_eq!(outputs.count(), 1, "unknown is not run: {told:?}");
}
