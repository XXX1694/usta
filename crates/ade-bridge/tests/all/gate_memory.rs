#![cfg(unix)]

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_bridge::latest_proof;
use ade_core::{
    BusEvent, CheckpointNews, Ended, GateStatus, ProjectId, Proof, TaskSession, TraceEvent,
    TraceKind, TracePayload,
};
use ade_project::{Approvals, Check, Gates};
use serde_json::{Value, json};

use crate::checkpoints::{asks, news, taken, wants};
use crate::support::{Rig, bash, hook, rig, stop};

const AGAIN: &str = "second fix in a row";
const HELD: &str = "not run again, no file changed since it passed";

pub fn repository() -> tempfile::TempDir {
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

pub async fn checked_by(rig: &mut Rig, folder: &Path, checks: &[(&str, &str)]) {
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

pub async fn stops(rig: &mut Rig, scratch: Option<&Path>) -> Option<String> {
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

pub async fn proof(rig: &mut Rig) -> Proof {
    if let Some(proof) = rig.seen.iter().rev().find_map(proof_in) {
        rig.seen.retain(|event| proof_in(event).is_none());
        return proof;
    }
    let proof = rig.until("the proof", proof_in).await;
    rig.seen.retain(|event| proof_in(event).is_none());
    proof
}

fn proof_in(event: &BusEvent) -> Option<Proof> {
    match event {
        BusEvent::Proof(proof) => Some(Proof::clone(proof)),
        _ => None,
    }
}

fn rows(rig: &Rig, held: bool) -> Vec<TraceEvent> {
    let mut rows = rig.rows();
    rows.retain(|row| row.kind == TraceKind::GateCheck && row.summary.contains(HELD) == held);
    rows
}

fn ran(rig: &Rig) -> Vec<String> {
    rows(rig, false)
        .into_iter()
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
    let runs = tempfile::tempdir().unwrap();
    let counted = runs.path().join("runs");
    let count = || std::fs::read_to_string(&counted).unwrap().lines().count();
    let tests = format!("echo run >> '{}'", counted.display());
    checked_by(
        &mut rig,
        folder.path(),
        &[("tests", &tests), ("lint", "true")],
    )
    .await;

    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!((ran(&rig).len(), count()), (2, 1));
    assert!(rows(&rig, true).is_empty());
    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!((ran(&rig).len(), count()), (2, 1));
    assert_eq!(rig.latest_session().gate_status, GateStatus::Passed);

    let held = rows(&rig, true);
    assert_eq!(held.len(), 2);
    for (row, (name, run)) in held
        .iter()
        .zip([("tests", tests.as_str()), ("lint", "true")])
    {
        let said = format!("{name}: {HELD}");
        let payload = TracePayload::Gate {
            check: name.to_owned(),
            command: run.to_owned(),
            status: GateStatus::Passed,
            output: said.clone(),
            ended: Some(Ended::Passed),
        };
        assert_eq!((&row.summary, &row.payload), (&said, &payload));
        assert!(!row.is_running());
    }

    std::fs::write(folder.path().join("code.txt"), "two").unwrap();
    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!((ran(&rig).len(), count()), (4, 2));
    assert_eq!(rows(&rig, true).len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_checks_wrote_themselves_is_not_a_change_after_them() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    std::fs::write(root.join("tidy.sh"), "sleep 0.1\necho tidy >> code.txt\n").unwrap();
    let checks = [
        ("lint", "true"),
        ("format", "sh tidy.sh --write"),
        ("tests", "echo all > coverage.txt"),
    ];
    checked_by(&mut rig, root, &checks).await;
    let path = root.join("code.txt");
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    std::fs::write(&path, "two\n").unwrap();
    let edit = json!({
        "tool_name": "Edit",
        "tool_use_id": "toolu_edit",
        "tool_input": { "file_path": path, "old_string": "a", "new_string": "b" },
        "tool_response": { "filePath": path, "structuredPatch": [] },
    });
    rig.told("PostToolUse", edit).await;
    assert_eq!(stops(&mut rig, None).await, None);
    let proof = proof(&mut rig).await;
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "two\ntidy\n");
    assert!(proof.is_proven(), "{:?}", proof.unproven());

    let files = ["code.txt", "coverage.txt"].map(str::to_owned);
    let read = || latest_proof(rig.home.path(), rig.session.id, root, &files).unwrap();
    assert!(read().is_proven(), "{:?}", read().unproven());
    tokio::time::sleep(Duration::from_millis(30)).await;
    std::fs::write(&path, "by hand\n").unwrap();
    assert!(!read().is_proven(), "a person came after the checks");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_proof_counts_a_check_that_was_not_run_again() {
    let mut rig = rig().await;
    let folder = repository();
    checked_by(&mut rig, folder.path(), &[("tests", "true")]).await;
    let path = folder.path().join("code.txt");
    for after in ["ls", "./generate.sh"] {
        rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
            .await;
        let edit = json!({
            "tool_name": "Edit",
            "tool_use_id": format!("toolu_edit_{after}"),
            "tool_input": { "file_path": path, "old_string": "a", "new_string": "b" },
            "tool_response": { "filePath": path, "structuredPatch": [] },
        });
        rig.told("PostToolUse", edit).await;
        rig.told("PostToolUse", bash(&format!("toolu_{after}"), after))
            .await;
        assert_eq!(stops(&mut rig, None).await, None);
        let proof = proof(&mut rig).await;
        assert_eq!(proof.checks.len(), 1);
        assert!(proof.is_proven(), "{after}: {:?}", proof.unproven());
    }
    assert_eq!((ran(&rig).len(), rows(&rig, true).len()), (1, 1));

    rig.told("UserPromptSubmit", json!({ "prompt": "What is it?" }))
        .await;
    rig.seen.clear();
    assert_eq!(stops(&mut rig, None).await, None);
    tokio::time::sleep(Duration::from_millis(500)).await;
    rig.quiet().await;
    let told = rig
        .seen
        .iter()
        .any(|event| matches!(event, BusEvent::Proof(_)));
    assert!(!told, "an answer without a change needs no proof");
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

#[tokio::test(flavor = "multi_thread")]
async fn files_brought_back_are_not_told_as_tested() {
    let mut rig = rig().await;
    let folder = repository();
    checked_by(&mut rig, folder.path(), &[("tests", "true")]).await;
    asks(&rig, "Add coupons").await;
    let point = taken(&mut rig).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    std::fs::write(folder.path().join("code.txt"), "two").unwrap();
    assert_eq!(stops(&mut rig, None).await, None);
    assert_eq!(rig.latest_session().gate_status, GateStatus::Passed);

    wants(&rig, &point.id);
    while !matches!(news(&mut rig).await, CheckpointNews::WentBack(_)) {}
    rig.quiet().await;
    let code = std::fs::read_to_string(folder.path().join("code.txt")).unwrap();
    assert_eq!(code, "one");
    assert_eq!(rig.latest_session().gate_status, GateStatus::NotRun);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turn_that_was_cut_short_is_not_told_as_tested() {
    for (event, body) in [
        ("Interrupt", json!({ "source": "user" })),
        ("StopFailure", json!({ "error": "rate_limit" })),
    ] {
        let mut rig = rig().await;
        let folder = repository();
        checked_by(&mut rig, folder.path(), &[("tests", "true")]).await;
        rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
            .await;
        std::fs::write(folder.path().join("code.txt"), "two").unwrap();
        assert_eq!(stops(&mut rig, None).await, None);
        assert_eq!(rig.latest_session().gate_status, GateStatus::Passed);

        rig.told("UserPromptSubmit", json!({ "prompt": "And a discount" }))
            .await;
        std::fs::write(folder.path().join("code.txt"), "three").unwrap();
        let cut = rig.told(event, body).await;
        assert_eq!(cut.gate_status, GateStatus::NotRun, "{event}");
    }
}
