#![cfg(unix)]

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_core::{
    BusEvent, Checkpoint, CheckpointNews, GoBack, Moment, Proof, TaskSession, TracePayload,
    WentBack,
};
use serde_json::{Value, json};

use crate::support::{self, Rig, by, hook, report, rig, stop};

const A: &str = "a0000000000000001";

pub fn repository() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("cart.rs"), "one\n").unwrap();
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

pub async fn works_in(rig: &mut Rig, folder: &Path) {
    let mut session = TaskSession::clone(&rig.session);
    session.project_root = folder.to_path_buf();
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
}

pub async fn asks(rig: &Rig, prompt: &str) -> (u16, String) {
    let body = hook("UserPromptSubmit", json!({ "prompt": prompt }));
    rig.send("/ask/UserPromptSubmit", &body).await
}

pub async fn news(rig: &mut Rig) -> CheckpointNews {
    rig.until("news of a checkpoint", |event| match event {
        BusEvent::Checkpoint(_, news) => Some(CheckpointNews::clone(news)),
        _ => None,
    })
    .await
}

pub async fn taken(rig: &mut Rig) -> Checkpoint {
    match news(rig).await {
        CheckpointNews::Taken(checkpoint) => checkpoint,
        other => panic!("not taken: {other:?}"),
    }
}

pub fn wants(rig: &Rig, checkpoint: &str) {
    rig.bus.go_back(GoBack {
        session_id: rig.session.id,
        checkpoint: checkpoint.to_owned(),
        seen: None,
        leave: Vec::new(),
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_remembers_the_files_and_the_person_can_bring_back_what_a_subagent_did() {
    let mut rig = rig().await;
    let folder = repository();
    works_in(&mut rig, folder.path()).await;
    let cart = folder.path().join("cart.rs");
    assert_eq!(asks(&rig, "Add coupons").await, (204, String::new()));
    let point = taken(&mut rig).await;
    assert_eq!(point.note, "Add coupons");

    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    std::fs::write(&cart, "written by a subagent\n").unwrap();
    wants(&rig, &point.id);
    let refused = news(&mut rig).await;
    assert!(
        matches!(&refused, CheckpointNews::Refused { reason } if reason.contains("still at work")),
        "{refused:?}"
    );
    assert_eq!(
        std::fs::read_to_string(&cart).unwrap(),
        "written by a subagent\n"
    );

    rig.told("SubagentStop", by(A, json!({}))).await;
    rig.told("Stop", stop("Done.", &[])).await;
    wants(&rig, &point.id);
    let CheckpointNews::WentBack(WentBack { written, to, .. }) = news(&mut rig).await else {
        panic!("the files did not come back");
    };
    assert_eq!((to, written), (point.id, vec!["cart.rs".to_owned()]));
    let row = rig.seen.iter().find_map(|event| match event {
        BusEvent::Trace(row) => match &row.payload {
            TracePayload::WentBack { to, before } => Some((*to, before.moment)),
            _ => None,
        },
        _ => None,
    });
    assert_eq!(row, Some((point.taken_at, Moment::Saved)), "the feed tells");
    assert_eq!(std::fs::read_to_string(&cart).unwrap(), "one\n");

    rig.quiet().await;
    let (status, body) = asks(&rig, "Try it another way").await;
    assert_eq!(status, 200, "{body}");
    let told: Value = serde_json::from_str(&body).unwrap();
    let told = told["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();
    assert!(
        told.contains("brought the files") && told.contains("cart.rs"),
        "{told}"
    );
    assert_eq!(asks(&rig, "Go on").await.0, 204);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_report_of_a_subagent_is_no_message_and_a_folder_without_git_is_told() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    works_in(&mut rig, folder.path()).await;
    let body = hook("UserPromptSubmit", report(A));
    assert_eq!(rig.send("/ask/UserPromptSubmit", &body).await.0, 204);
    asks(&rig, "Add coupons").await;
    let CheckpointNews::NotTaken { reason } = news(&mut rig).await else {
        panic!("a point without git");
    };
    assert!(reason.contains("no git repository"), "{reason}");
    let told = rig
        .seen
        .iter()
        .filter(|event| matches!(event, BusEvent::Checkpoint(..)))
        .count();
    assert!(told <= 1, "{told}");
}

#[tokio::test(flavor = "multi_thread")]
async fn when_the_task_is_over_its_proof_is_written_beside_the_data_of_the_session() {
    let mut rig = rig().await;
    let folder = repository();
    works_in(&mut rig, folder.path()).await;
    asks(&rig, "Add coupons").await;
    taken(&mut rig).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    std::fs::write(folder.path().join("cart.rs"), "one\ntwo\n").unwrap();
    rig.told("Stop", stop("The cart takes coupons. More.", &[]))
        .await;
    let proof = rig
        .until("the proof", |event| match event {
            BusEvent::Proof(proof) => Some(ade_core::Proof::clone(proof)),
            _ => None,
        })
        .await;
    assert_eq!(proof.asked, "Add coupons");
    assert_eq!(proof.changes[0].path, "cart.rs");
    assert_eq!(proof.said.as_deref(), Some("The cart takes coupons."));
    assert_eq!(
        proof.unproven(),
        ["No check has passed since the last change"]
    );
    let kept = rig
        .home
        .path()
        .join("proofs")
        .join(rig.session.id.to_string());
    let pages = std::fs::read_dir(&kept).unwrap().count();
    assert_eq!(pages, 2);
    assert!(!folder.path().join("proofs").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn files_do_not_go_back_under_another_session_at_work_in_the_same_repository() {
    let mut rig = rig().await;
    let folder = repository();
    std::fs::create_dir(folder.path().join("app")).unwrap();
    works_in(&mut rig, folder.path()).await;
    asks(&rig, "Add coupons").await;
    let point = taken(&mut rig).await;
    let mine = rig.session.clone();
    let other = TaskSession::new("Other", "", folder.path().join("app"));
    rig.bus.publish_session(other.clone());
    rig.quiet().await;
    rig.session = other;
    rig.told("UserPromptSubmit", json!({ "prompt": "Write the draft" }))
        .await;
    std::fs::write(folder.path().join("cart.rs"), "by the other\n").unwrap();
    rig.session = mine.clone();
    wants(&rig, &point.id);
    let refused = news(&mut rig).await;
    assert!(
        matches!(&refused, CheckpointNews::Refused { reason } if reason.contains("Another session")),
        "{refused:?}"
    );
    let text = std::fs::read_to_string(folder.path().join("cart.rs")).unwrap();
    assert_eq!(text, "by the other\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn that_the_files_are_not_kept_is_said_in_the_chat_once() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    works_in(&mut rig, folder.path()).await;
    for prompt in ["Add coupons", "And tests"] {
        asks(&rig, prompt).await;
        news(&mut rig).await;
    }
    rig.quiet().await;
    let said: Vec<_> = rig
        .rows()
        .into_iter()
        .filter(|row| row.summary.starts_with("The files are not remembered"))
        .collect();
    assert_eq!(said.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_taken_out_of_usta_leaves_no_stored_files_behind() {
    let mut rig = rig().await;
    let folder = repository();
    let project = ade_core::ProjectId::new();
    rig.session.project_id = Some(project);
    works_in(&mut rig, folder.path()).await;
    asks(&rig, "Add coupons").await;
    taken(&mut rig).await;
    let own = folder.path().join(".git/usta/checkpoints");
    assert!(own.exists());
    rig.bus.publish_project_removed(project);
    for _ in 0..100 {
        if !own.exists() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the points are still there");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_resumed_session_hears_which_files_are_not_committed_yet() {
    let mut rig = rig().await;
    let folder = repository();
    works_in(&mut rig, folder.path()).await;
    std::fs::write(folder.path().join("cart.rs"), "two\n").unwrap();
    std::fs::write(folder.path().join("new file.rs"), "").unwrap();
    let body = hook("SessionStart", json!({ "source": "resume" }));
    let (status, body) = rig.send("/ask/SessionStart", &body).await;
    assert_eq!(status, 200, "{body}");
    assert!(
        body.contains("- Files not committed yet: cart.rs, new file.rs"),
        "{body}"
    );
}

type Change = fn(&Path);

async fn proof_when(change_after_the_check: impl Fn(&Path), in_git: bool) -> Proof {
    let mut rig = rig().await;
    let folder = if in_git {
        repository()
    } else {
        tempfile::tempdir().unwrap()
    };
    let root = folder.path();
    works_in(&mut rig, root).await;
    asks(&rig, "Add coupons").await;
    news(&mut rig).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    std::fs::write(root.join("spare.rs"), "spare\n").unwrap();
    for name in ["cart.rs", "coupons.rs"] {
        std::fs::write(root.join(name), "two\n").unwrap();
        let edit = json!({
            "tool_name": "Edit",
            "tool_use_id": format!("toolu_{name}"),
            "tool_input": { "file_path": root.join(name), "old_string": "a", "new_string": "b" },
            "tool_response": { "filePath": root.join(name), "structuredPatch": [] },
        });
        rig.told("PostToolUse", edit).await;
    }
    tokio::time::sleep(Duration::from_millis(30)).await;
    let mut call = support::bash("toolu_test", "cargo test");
    rig.told("PreToolUse", call.clone()).await;
    call["tool_response"] = json!({ "stdout": "ok", "stderr": "" });
    rig.told("PostToolUse", call).await;
    change_after_the_check(root);
    rig.told("Stop", stop("Done.", &[])).await;
    rig.until("the proof", |event| match event {
        BusEvent::Proof(proof) => Some(Proof::clone(proof)),
        _ => None,
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_somebody_else_changed_after_the_check_leaves_the_proof_open() {
    let untouched = proof_when(|_| {}, true).await;
    assert!(untouched.is_proven(), "{untouched:?}");
    let changes: [(&str, Change); 3] = [
        ("a new file", |root| {
            std::fs::write(root.join("by hand.rs"), "x\n").unwrap();
        }),
        ("a file put back as it was", |root| {
            std::fs::write(root.join("cart.rs"), "one\n").unwrap();
        }),
        ("an old file under a new name", |root| {
            std::fs::rename(root.join("spare.rs"), root.join("coupons.rs")).unwrap();
        }),
    ];
    for (what, change) in changes {
        let proof = proof_when(change, true).await;
        assert!(!proof.is_proven(), "{what}: {proof:?}");
    }
    let put_back = |root: &Path| std::fs::write(root.join("cart.rs"), "x\n").unwrap();
    assert!(!proof_when(put_back, false).await.is_proven());
}
