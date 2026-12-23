#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Proof, TaskSession, TraceKind, TracePayload};
use serde_json::{Value, json};

use support::{Rig, bash, rig, stop};

async fn proof(rig: &mut Rig) -> Proof {
    rig.until("the proof", |event| match event {
        BusEvent::Proof(proof) => Some(Proof::clone(proof)),
        _ => None,
    })
    .await
}

async fn edits(rig: &mut Rig, folder: &Path) {
    let path = folder.join("cart.rs");
    let edit = json!({
        "tool_name": "Edit",
        "tool_use_id": "toolu_edit",
        "tool_input": { "file_path": path, "old_string": "a", "new_string": "b" },
        "tool_response": { "filePath": path, "structuredPatch": [] },
    });
    rig.told("PostToolUse", edit).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_sent_to_the_background_has_no_result_yet() {
    let mut rig = rig().await;
    let prompt = json!({ "prompt": "Add coupons" });
    rig.told("UserPromptSubmit", prompt).await;
    edits(&mut rig, Path::new("/work")).await;
    for (id, task, wanted) in [
        ("toolu_1", json!("b1"), None),
        ("toolu_2", json!(7), None),
        ("toolu_3", json!(""), Some(0)),
        ("toolu_4", Value::Null, Some(0)),
    ] {
        let run = if wanted.is_none() { "npm test" } else { "ls" };
        let mut call = bash(id, run);
        rig.told("PreToolUse", call.clone()).await;
        call["tool_response"] = json!({ "stdout": "", "backgroundTaskId": task });
        rig.told("PostToolUse", call).await;
        let mut rows = rig.rows();
        rows.retain(|row| row.kind == TraceKind::Command);
        let row = rows.pop().unwrap();
        assert!(!row.is_running(), "{task}");
        let TracePayload::Command { exit_code, .. } = row.payload else {
            panic!("not a command: {:?}", row.payload);
        };
        assert_eq!(exit_code, wanted, "{task}");
    }
    rig.told("Stop", stop("Done.", &[])).await;
    let proof = proof(&mut rig).await;
    assert!(proof.ran.is_empty(), "{:?}", proof.ran);
    assert!(!proof.is_proven());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_at_work_in_the_same_folder_is_named_in_the_proof() {
    let folder = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let (here, there) = (folder.path(), elsewhere.path());
    for (what, root, before, during, wanted) in [
        (
            "at work before",
            here,
            AgentStatus::Working,
            AgentStatus::Idle,
            true,
        ),
        (
            "at work during",
            here,
            AgentStatus::Idle,
            AgentStatus::Working,
            true,
        ),
        ("at rest", here, AgentStatus::Idle, AgentStatus::Done, false),
        (
            "elsewhere",
            there,
            AgentStatus::Working,
            AgentStatus::Working,
            false,
        ),
    ] {
        let mut rig = rig().await;
        let mut own = TaskSession::clone(&rig.session);
        own.project_root = here.to_path_buf();
        own.touch();
        own.updated_at += Duration::from_millis(5);
        rig.bus.publish_session(own);
        let mut other = TaskSession::new("Another", "", root);
        other.agent_status = before;
        rig.bus.publish_session(other.clone());
        rig.quiet().await;
        let prompt = json!({ "prompt": "Add coupons" });
        rig.told("UserPromptSubmit", prompt).await;
        other.agent_status = during;
        other.touch();
        other.updated_at += Duration::from_millis(5);
        rig.bus.publish_session(other);
        edits(&mut rig, here).await;
        rig.told("Stop", stop("Done.", &[])).await;
        let proof = proof(&mut rig).await;
        assert_eq!(proof.shared, wanted, "{what}");
        let said = proof
            .unproven()
            .iter()
            .any(|open| open.starts_with("Another session"));
        assert_eq!(said, wanted, "{what}");
    }
}
