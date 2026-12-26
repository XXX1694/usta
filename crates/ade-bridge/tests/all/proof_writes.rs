#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_bridge::latest_proof;
use ade_core::{Proof, Tone};
use ade_git::Checkpoints;
use serde_json::json;
use tempfile::TempDir;

use crate::checkpoints::{asks, taken};
use crate::gate_memory::{checked_by, proof, repository, stops};
use crate::support::{Rig, rig};

const AN_INSTANT: Duration = Duration::from_millis(50);

struct Signs {
    folder: TempDir,
}

impl Signs {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self { folder }
    }

    fn began(&self) -> PathBuf {
        self.folder.path().join("began")
    }

    fn goes_on(&self) -> PathBuf {
        self.folder.path().join("goes-on")
    }

    fn check(&self, writes: &str) -> String {
        let (began, goes_on) = (self.began(), self.goes_on());
        format!(
            "touch '{}'; while ! test -f '{}'; do sleep 0.02; done; {writes}",
            began.display(),
            goes_on.display()
        )
    }

    async fn while_it_runs(&self, does: impl FnOnce()) {
        while !self.began().exists() {
            tokio::time::sleep(AN_INSTANT).await;
        }
        tokio::time::sleep(AN_INSTANT).await;
        does();
        tokio::time::sleep(AN_INSTANT).await;
        std::fs::write(self.goes_on(), "").unwrap();
    }
}

async fn adds_coupons(rig: &mut Rig, path: &Path) {
    asks(rig, "Add coupons").await;
    taken(rig).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    std::fs::write(path, "two\n").unwrap();
    let edit = json!({
        "tool_name": "Edit",
        "tool_use_id": "toolu_edit",
        "tool_input": { "file_path": path, "old_string": "a", "new_string": "b" },
        "tool_response": { "filePath": path, "structuredPatch": [] },
    });
    rig.told("PostToolUse", edit).await;
}

fn is_not_checked(proof: &Proof) {
    let evidence = proof.evidence().unwrap();
    assert_eq!(evidence.tone, Tone::Open, "{}", evidence.line);
    assert!(!proof.is_proven());
}

fn after_a_restart(rig: &Rig, root: &Path) -> Proof {
    latest_proof(rig.home.path(), rig.session.id, root, &[]).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_somebody_changed_while_the_tests_ran_is_not_checked() {
    let mut rig = rig().await;
    let folder = repository();
    let (root, signs) = (folder.path(), Signs::new());
    let makefile = format!("test:\n\t@{}\n", signs.check("true"));
    std::fs::write(root.join("Makefile"), makefile).unwrap();
    checked_by(&mut rig, root, &[("tests", "make test")]).await;
    let path = root.join("code.txt");
    adds_coupons(&mut rig, &path).await;
    let by_hand = signs.while_it_runs(|| std::fs::write(&path, "by hand\n").unwrap());
    let (told, ()) = tokio::join!(stops(&mut rig, None), by_hand);
    assert_eq!(told, None, "the tests passed");
    is_not_checked(&proof(&mut rig).await);
    is_not_checked(&after_a_restart(&rig, root));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_report_that_the_tests_leave_is_theirs() {
    let mut rig = rig().await;
    let folder = repository();
    let (root, signs) = (folder.path(), Signs::new());
    let makefile = format!("test:\n\t@{}\n", signs.check("echo all > coverage.txt"));
    std::fs::write(root.join("Makefile"), makefile).unwrap();
    checked_by(&mut rig, root, &[("tests", "make test")]).await;
    adds_coupons(&mut rig, &root.join("code.txt")).await;
    let nobody = signs.while_it_runs(|| ());
    let (told, ()) = tokio::join!(stops(&mut rig, None), nobody);
    assert_eq!(told, None, "the tests passed");
    let proof = proof(&mut rig).await;
    let mut changed = proof.changes.iter().map(|change| change.path.as_str());
    assert!(changed.any(|path| path == "coverage.txt"), "{proof:?}");
    assert!(proof.is_proven(), "{:?} {proof:#?}", proof.unproven());
    assert!(after_a_restart(&rig, root).is_proven());
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_saved_in_code_while_a_check_wrote_is_known_after_a_restart() {
    let mut rig = rig().await;
    let folder = repository();
    let (root, signs) = (folder.path(), Signs::new());
    let tidies = signs.check("echo tidy >> code.txt");
    checked_by(&mut rig, root, &[("format", &tidies)]).await;
    let path = root.join("code.txt");
    adds_coupons(&mut rig, &path).await;
    let in_code = signs.while_it_runs(|| {
        std::fs::write(&path, "by hand\n").unwrap();
        Checkpoints::are_saved_by_hand(root, std::slice::from_ref(&path)).unwrap();
    });
    let (told, ()) = tokio::join!(stops(&mut rig, None), in_code);
    assert_eq!(told, None, "the check passed");
    is_not_checked(&proof(&mut rig).await);
    is_not_checked(&after_a_restart(&rig, root));
}
