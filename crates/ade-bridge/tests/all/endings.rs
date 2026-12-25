#![cfg(unix)]

use std::path::Path;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, GateStatus, ProjectId, SessionChange, TaskSession};
use ade_project::{Approvals, Check, Gates};
use ade_words::Told;
use serde_json::json;

use crate::support::{self, Rig, bash, rig};

async fn from_the_window(rig: &mut Rig, change: impl FnOnce(&mut TaskSession)) {
    let mut session = rig.latest_session();
    change(&mut session);
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
}

async fn checking(rig: &mut Rig, folder: &Path) -> (ProjectId, tokio::net::TcpStream) {
    let project = ProjectId::new();
    let gates = Gates::of([Check::new("slow", "echo $$ > shell.pid; sleep 30")]);
    Approvals::at(rig.home.path())
        .approve(project, &gates)
        .unwrap();
    let folder = folder.to_path_buf();
    from_the_window(rig, |session| {
        session.project_id = Some(project);
        session.project_root = folder;
    })
    .await;
    let body = support::hook("Stop", support::stop("Done.", &[]));
    let waiting = rig.open("/ask/Stop", &body).await;
    rig.until("the check to start", |event| match event {
        BusEvent::Session(session) if session.gate_status == GateStatus::Running => Some(()),
        _ => None,
    })
    .await;
    (project, waiting)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removed_project_does_not_bring_its_session_back() {
    let mut rig = rig().await;
    rig.told("SessionStart", json!({ "source": "startup" }))
        .await;
    let folder = tempfile::tempdir().unwrap();
    let (project, waiting) = checking(&mut rig, folder.path()).await;
    let written = folder.path().join("shell.pid");
    let mut pid = String::new();
    for _ in 0..100 {
        pid = std::fs::read_to_string(&written).unwrap_or_default();
        if !pid.trim().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    rig.bus.publish_project_removed(project);
    rig.quiet().await;
    rig.seen.clear();
    drop(waiting);
    let late = support::hook("SessionStart", json!({ "source": "startup" }));
    assert_eq!(rig.send("/notify/SessionStart", &late).await.0, 204);
    let ended = support::hook("SessionEnd", json!({ "reason": "other" }));
    assert_eq!(rig.send("/notify/SessionEnd", &ended).await.0, 204);
    rig.quiet().await;
    assert!(rig.seen.is_empty(), "{:?}", rig.seen);
    let alive = std::process::Command::new("/bin/kill")
        .args(["-0", pid.trim()])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(!alive.success(), "the check {pid} is still running");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_ended_session_is_not_woken_by_a_late_event() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    rig.told("PreToolUse", bash("toolu_own", "make all")).await;
    from_the_window(&mut rig, |session| {
        session.agent_status = AgentStatus::Done;
        session.activity = Some("The agent exited".to_owned());
        session.attention = None;
    })
    .await;
    assert!(rig.rows().iter().all(|row| !row.is_running()));

    for (event, extra) in [
        ("PreToolUse", bash("toolu_late", "ls")),
        (
            "Notification",
            json!({ "message": "?", "notification_type": "elicitation_dialog" }),
        ),
        ("PreCompact", json!({ "trigger": "auto" })),
        ("StopFailure", json!({ "error": "server_error" })),
    ] {
        let late = rig.told(event, extra).await;
        assert_eq!(late.agent_status, AgentStatus::Done, "{event}");
        assert_eq!(late.attention, None, "{event}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_prompt_does_not_leave_the_checks_running_in_the_header() {
    let mut rig = rig().await;
    rig.told("SessionStart", json!({ "source": "startup" }))
        .await;
    let folder = tempfile::tempdir().unwrap();
    let (_, _waiting) = checking(&mut rig, folder.path()).await;
    let asked = rig
        .told("UserPromptSubmit", json!({ "prompt": "Wait, one more" }))
        .await;
    assert_eq!(asked.gate_status, GateStatus::NotRun);
    assert_eq!(asked.agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turn_of_an_agent_that_is_gone_is_over_when_its_host_says_so() {
    let mut rig = rig().await;
    rig.told("SessionStart", json!({ "source": "startup" }))
        .await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Fix it" }))
        .await;
    let begins_again = json!({ "source": "resume" });
    from_the_window(&mut rig, |session| session.agent_status = AgentStatus::Idle).await;
    rig.told("SessionStart", begins_again.clone()).await;
    let known = rig.latest_session();
    assert_eq!(known.agent_status, AgentStatus::Working, "an old copy");

    let rest = SessionChange::Settled {
        status: AgentStatus::Idle,
        note: Told::Resuming.into(),
        trouble: None,
    };
    from_the_window(&mut rig, |session| *session = rest.on(session).unwrap()).await;
    rig.told("SessionStart", begins_again).await;
    let known = rig.latest_session();
    assert_eq!(known.agent_status, AgentStatus::Idle);
    rig.told("UserPromptSubmit", json!({ "prompt": "continue" }))
        .await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turn_that_was_paused_goes_on_and_ends_like_any_other() {
    let mut rig = rig().await;
    rig.told("SessionStart", json!({ "source": "startup" }))
        .await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Fix it" }))
        .await;
    let (halts, id) = (rig.bridge.halts(), rig.session.id);
    halts.stops(id, "the reserve is kept");
    let call = support::hook("PreToolUse", bash("toolu_1", "ls"));
    let (_, told) = rig.send("/ask/PreToolUse", &call).await;
    assert!(told.contains("\"continue\":false"), "{told}");
    rig.quiet().await;
    let rest = SessionChange::Settled {
        status: AgentStatus::Idle,
        note: Told::PlanLimit.into(),
        trouble: None,
    };
    from_the_window(&mut rig, |session| *session = rest.on(session).unwrap()).await;
    halts.lets_go_on(id);
    let goes_on = json!({ "prompt": "continue" });
    let working = rig.told("UserPromptSubmit", goes_on).await;
    assert_eq!(working.agent_status, AgentStatus::Working);
    let (_, ended) = rig.stops("It is done", &[]).await;
    assert_eq!(ended.agent_status, AgentStatus::Idle);
    assert!(ended.rested_at > working.turn_started_at, "{ended:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_limit_that_was_waited_out_is_no_trouble_any_more() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Fix it" }))
        .await;
    let limit = json!({ "error": "rate_limit", "last_assistant_message": "session limit" });
    let failed = rig.told("StopFailure", limit).await;
    assert_eq!(failed.agent_status, AgentStatus::NeedsYou);
    assert!(failed.trouble.is_some());
    let rest = SessionChange::Settled {
        status: AgentStatus::Idle,
        note: Told::Resuming.into(),
        trouble: None,
    };
    from_the_window(&mut rig, |session| *session = rest.on(session).unwrap()).await;
    let known = rig
        .told("SessionStart", json!({ "source": "resume" }))
        .await;
    assert_eq!(known.agent_status, AgentStatus::Idle);
    assert_eq!(known.trouble, None);
}
