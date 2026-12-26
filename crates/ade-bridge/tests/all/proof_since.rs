#![cfg(unix)]

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_bridge::{latest_proof, proof_of_its_work};
use ade_core::{BusEvent, Proof, TaskSession, Tone};
use ade_project::{CONFIG_FILE, Config, OwnConfigs};
use serde_json::json;

use crate::checkpoints::repository;
use crate::support::{Rig, bash, rig, stop};

fn commits(root: &Path) {
    for arguments in [
        vec!["add", "--all"],
        vec!["commit", "--quiet", "-m", "work"],
    ] {
        let done = Command::new("git")
            .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
            .args(arguments)
            .current_dir(root)
            .status()
            .unwrap();
        assert!(done.success());
    }
}

async fn runs(rig: &mut Rig, id: &str, command: &str) {
    let mut call = bash(id, command);
    rig.told("PreToolUse", call.clone()).await;
    call["tool_response"] = json!({ "stdout": "ok", "stderr": "" });
    rig.told("PostToolUse", call).await;
}

async fn turn(rig: &mut Rig, root: &Path, commands: &[&str]) -> Proof {
    let mut session = TaskSession::clone(&rig.session);
    session.project_root = root.to_path_buf();
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    std::fs::write(root.join("cart.rs"), "two\n").unwrap();
    let edit = json!({
        "tool_name": "Edit",
        "tool_use_id": "toolu_edit",
        "tool_input": { "file_path": root.join("cart.rs"), "old_string": "a", "new_string": "b" },
        "tool_response": { "filePath": root.join("cart.rs"), "structuredPatch": [] },
    });
    rig.told("PostToolUse", edit).await;
    tokio::time::sleep(Duration::from_millis(30)).await;
    for (at, command) in commands.iter().enumerate() {
        runs(rig, &format!("toolu_{at}"), command).await;
    }
    rig.told("Stop", stop("Done.", &[])).await;
    let proof = rig
        .until("the proof", |event| match event {
            BusEvent::Proof(proof) => Some(Proof::clone(proof)),
            _ => None,
        })
        .await;
    tokio::time::sleep(Duration::from_millis(30)).await;
    proof
}

fn read(rig: &Rig, root: &Path) -> Proof {
    latest_proof(rig.home.path(), rig.session.id, root, &[]).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_commit_of_the_same_files_keeps_the_proof_and_a_commit_of_others_does_not() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    std::fs::write(root.join("notes.rs"), "mine\n").unwrap();
    commits(root);
    let proof = turn(&mut rig, root, &["cargo test"]).await;
    assert!(proof.is_proven(), "{proof:?}");

    commits(root);
    let same = read(&rig, root);
    assert!(same.is_proven(), "nothing but the commit: {same:?}");

    std::fs::write(root.join("notes.rs"), "by hand\n").unwrap();
    commits(root);
    for _ in 0..2 {
        let changed = read(&rig, root);
        assert!(!changed.is_proven(), "{changed:?}");
        let evidence = changed.evidence().unwrap();
        assert_eq!(evidence.tone, Tone::Open, "{}", evidence.line);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_committed_stays_checked_whoever_writes_after_that() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    let proof = turn(&mut rig, root, &["cargo test"]).await;
    assert!(proof.is_proven(), "{proof:?}");
    commits(root);
    tokio::time::sleep(Duration::from_millis(2_100)).await;
    std::fs::write(root.join("cart.rs"), "three\n").unwrap();
    let files = ["cart.rs".to_owned()];
    let read = || proof_of_its_work(rig.home.path(), rig.session.id, root, &files).unwrap();
    assert!(read().is_proven(), "another session wrote it: {:?}", read());
    assert!(read().is_committed, "it is not of what lies there now");
    commits(root);
    assert!(read().is_proven(), "and committed it");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_changed_between_the_check_and_the_commit_is_not_checked() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    let proof = turn(&mut rig, root, &["cargo test"]).await;
    assert!(proof.is_proven(), "{proof:?}");
    std::fs::write(root.join("cart.rs"), "by hand\n").unwrap();
    commits(root);
    let read = proof_of_its_work(rig.home.path(), rig.session.id, root, &[]).unwrap();
    assert!(!read.is_proven(), "{read:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_that_was_seen_once_is_not_forgotten() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    turn(&mut rig, root, &["cargo test"]).await;
    let by_hand = root.join("by hand.rs");
    std::fs::write(&by_hand, "x\n").unwrap();
    let files = ["by hand.rs".to_owned()];
    let seen = latest_proof(rig.home.path(), rig.session.id, root, &files).unwrap();
    assert!(!seen.is_proven(), "{seen:?}");
    assert!(
        !read(&rig, root).is_proven(),
        "git does not show it any more"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_config_that_usta_wrote_is_not_a_change_after_the_check() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    let proof = turn(&mut rig, root, &["cargo test"]).await;
    assert!(proof.is_proven(), "{proof:?}");
    let mut config = Config::default();
    config.run.dev = Some("npm run dev".to_owned());
    let own = OwnConfigs::at(rig.home.path());
    own.remember(root, &config).unwrap();
    config.save(root).unwrap();
    let files = [CONFIG_FILE.to_owned()];
    let read = |rig: &Rig| latest_proof(rig.home.path(), rig.session.id, root, &files).unwrap();
    assert!(read(&rig).is_proven(), "Usta wrote it: {:?}", read(&rig));

    config.run.dev = Some("npm run evil".to_owned());
    config.save(root).unwrap();
    assert!(!read(&rig).is_proven(), "somebody else changed it");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shell_left_in_a_folder_tests_only_that_folder() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    std::fs::create_dir(root.join("api")).unwrap();
    let proof = turn(&mut rig, root, &["cd api", "cargo test"]).await;
    let evidence = proof.evidence().unwrap();
    assert_eq!(
        (evidence.tone, evidence.line.as_str()),
        (Tone::Open, "Some tests passed. The rest was not run.")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_program_that_is_not_there_is_not_a_failed_test() {
    let mut rig = rig().await;
    let folder = repository();
    let root = folder.path();
    let first = turn(&mut rig, root, &[]).await;
    assert!(!first.is_proven());
    rig.told("UserPromptSubmit", json!({ "prompt": "Test it" }))
        .await;
    let path = root.join("cart.rs");
    let edit = json!({
        "tool_name": "Edit",
        "tool_use_id": "toolu_again",
        "tool_input": { "file_path": path, "old_string": "a", "new_string": "b" },
        "tool_response": { "filePath": path, "structuredPatch": [] },
    });
    rig.told("PostToolUse", edit).await;
    let mut call = bash("toolu_missing", "pytest");
    rig.told("PreToolUse", call.clone()).await;
    call["error"] = json!("Exit code 127\n/bin/bash: pytest: command not found");
    rig.told("PostToolUseFailure", call).await;
    rig.told("Stop", stop("Done.", &[])).await;
    let proof = rig
        .until("the second proof", |event| match event {
            BusEvent::Proof(proof) if proof.asked == "Test it" => Some(Proof::clone(proof)),
            _ => None,
        })
        .await;
    let evidence = proof.evidence().unwrap();
    assert_eq!(
        (evidence.tone, evidence.line.as_str()),
        (
            Tone::Unable,
            "Could not check. Tests did not start: the program was not found."
        )
    );
}
