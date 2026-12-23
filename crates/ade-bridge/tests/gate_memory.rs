#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_core::{GateStatus, ProjectId, TaskSession, TraceKind, TracePayload};
use ade_project::{Approvals, Check, Gates};
use serde_json::{Value, json};

use support::{Rig, hook, rig, stop};

const AGAIN: &str = "second fix in a row";

fn repository() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("code.txt"), "one").unwrap();
    for arguments in [
        vec!["init", "--quiet"],
        vec!["add", "--all"],
        vec!["commit", "--quiet", "--message=start"],
    ] {
        let done = Command::new("git")
            .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
            .args(arguments)
            .current_dir(folder.path())
            .status()
            .unwrap();
        assert!(done.success());
    }
    folder
}

async fn checked_by(rig: &mut Rig, folder: &Path, checks: &[(&str, &str)]) {
    let project = ProjectId::new();
    let gates = Gates::of(checks.iter().map(|(name, run)| Check::new(*name, *run)));
    Approvals::at(rig.home.path())
        .approve(project, &gates)
        .unwrap();
    let mut session = TaskSession::clone(&rig.session);
    session.project_id = Some(project);
    session.project_root = folder.to_path_buf();
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
}

async fn stops(rig: &mut Rig, scratch: Option<&Path>) -> Option<String> {
    let mut body = stop("Done.", &[]);
    if let Some(scratch) = scratch {
        body["scratchpad_dir"] = json!(scratch);
    }
    let (status, answer) = rig.send("/ask/Stop", &hook("Stop", body)).await;
    rig.quiet().await;
    if status == 204 {
        return None;
    }
    let answer: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(answer["decision"], "block");
    Some(answer["reason"].as_str().unwrap().to_owned())
}

fn ran(rig: &Rig) -> Vec<String> {
    rig.rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::GateCheck)
        .filter_map(|row| match row.payload {
            TracePayload::Gate { check, .. } => Some(check),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn checks_that_passed_are_not_run_again_until_a_file_changes() {
    let mut rig = rig().await;
    let folder = repository();
    checked_by(&mut rig, folder.path(), &[("tests", "true")]).await;

    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!(ran(&rig).len(), 1);
    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!(ran(&rig).len(), 1);
    assert_eq!(rig.latest_session().gate_status, GateStatus::Passed);

    std::fs::write(folder.path().join("code.txt"), "two").unwrap();
    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!(ran(&rig).len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_check_runs_again_even_when_no_file_changed() {
    let mut rig = rig().await;
    let folder = repository();
    checked_by(&mut rig, folder.path(), &[("tests", "echo no; exit 1")]).await;
    assert!(stops(&mut rig, None).await.is_some());
    assert!(stops(&mut rig, None).await.is_some());
    assert_eq!(ran(&rig).len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_failed_is_checked_first_the_next_time() {
    let mut rig = rig().await;
    let folder = repository();
    let tests = "test -f fixed || { echo broken; exit 1; }";
    checked_by(
        &mut rig,
        folder.path(),
        &[("format", "true"), ("tests", tests)],
    )
    .await;
    assert!(stops(&mut rig, None).await.is_some());
    std::fs::write(folder.path().join("fixed"), "").unwrap();
    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!(ran(&rig), ["format", "tests", "tests", "format"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn after_two_fixes_that_did_not_help_the_agent_is_told_to_think_again() {
    let mut rig = rig().await;
    let folder = repository();
    checked_by(&mut rig, folder.path(), &[("tests", "echo no; exit 1")]).await;
    assert!(!stops(&mut rig, None).await.unwrap().contains(AGAIN));
    assert!(!stops(&mut rig, None).await.unwrap().contains(AGAIN));
    assert!(stops(&mut rig, None).await.unwrap().contains(AGAIN));
    assert_eq!(stops(&mut rig, None).await, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_output_is_kept_whole_in_the_agents_own_scratch_folder() {
    let mut rig = rig().await;
    let folder = repository();
    let scratch = tempfile::tempdir().unwrap();
    let noisy = "i=0; while [ $i -lt 900 ]; do echo \"compiling $i\"; i=$((i+1)); done; \
                 echo 'error: cart is empty'; exit 1";
    checked_by(&mut rig, folder.path(), &[("tests", noisy)]).await;
    let reason = stops(&mut rig, Some(scratch.path())).await.unwrap();
    let log = scratch.path().join("usta-checks/tests.log");
    assert!(reason.contains(&log.display().to_string()), "{reason}");
    assert!(reason.contains("error: cart is empty"));
    assert!(reason.len() < noisy.len() + 700, "{}", reason.len());
    assert!(
        std::fs::read_to_string(log)
            .unwrap()
            .contains("compiling 0\n")
    );
}
