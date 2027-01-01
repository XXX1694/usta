#![cfg(unix)]

use std::path::Path;

use ade_core::{BusEvent, TraceKind};
use ade_git::{Checkpoints, GitError};
use serde_json::json;

use crate::checkpoints::{asks, repository, taken, works_in};
use crate::copies::copy_of;
use crate::support::{Rig, hook, rig, stop};

const OWN: &str = ".git/usta";
const KEPT: &str = "checkpoints/objects";

async fn a_turn(rig: &mut Rig, prompt: &str) {
    assert_eq!(asks(rig, prompt).await.0, 204);
    rig.told("UserPromptSubmit", json!({ "prompt": prompt }))
        .await;
    rig.told("Stop", stop("Done.", &[])).await;
}

async fn a_session_begins(rig: &Rig) {
    let body = hook("SessionStart", json!({ "source": "startup" }));
    let (status, _) = rig.send("/ask/SessionStart", &body).await;
    assert!(status == 200 || status == 204, "{status}");
}

fn heard_of_a_point(rig: &Rig) -> bool {
    let is_one = |event: &BusEvent| matches!(event, BusEvent::Checkpoint(..));
    rig.seen.iter().any(is_one)
}

fn says_files_were_not_kept(rig: &Rig) -> bool {
    rig.rows()
        .iter()
        .any(|row| row.kind == TraceKind::Error && row.summary.to_string().contains("remembered"))
}

fn the_look_of_go_back(folder: &Path, rig: &Rig, point: &str) {
    let looked = Checkpoints::of(folder, &rig.session.id.to_string()).unwrap();
    assert_eq!(looked.list().unwrap(), [], "the window is offered no point");
    let compared = looked.foresee(point);
    assert!(
        matches!(compared, Err(GitError::TakenOut(_))),
        "{compared:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn after_a_leave_a_session_there_keeps_no_point_and_git_usta_does_not_come_back() {
    let mut rig = rig().await;
    let folder = repository();
    let project = folder.path();
    works_in(&mut rig, project).await;
    let installer = rig.bridge.installer();
    installer.install(project).unwrap();
    assert_eq!(asks(&rig, "Add coupons").await.0, 204);
    let point = taken(&mut rig).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Add coupons" }))
        .await;
    rig.told("Stop", stop("Done.", &[])).await;
    assert!(project.join(OWN).join(KEPT).is_dir());

    installer.goes_out_of(project).unwrap();
    assert!(!project.join(OWN).exists(), "the leave took it");
    rig.seen.clear();

    a_session_begins(&rig).await;
    a_turn(&mut rig, "Try it another way").await;
    a_turn(&mut rig, "And once more").await;
    the_look_of_go_back(project, &rig, &point.id);

    assert!(!project.join(OWN).exists(), "nothing brought it back");
    assert!(installer.was_taken_out_of(project));
    assert!(
        !installer.would_take_something(project),
        "so Remove is not offered for it again"
    );
    assert!(!heard_of_a_point(&rig), "no point, and no refusal either");
    assert!(!says_files_were_not_kept(&rig), "it is no fault");

    installer.install(project).unwrap();
    assert_eq!(asks(&rig, "Now keep them again").await.0, 204);
    let again = taken(&mut rig).await;
    assert_eq!(again.note, "Now keep them again");
    assert!(project.join(OWN).join(KEPT).is_dir());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_in_a_copy_of_a_project_that_was_left_keeps_no_point_in_its_git_folder() {
    let mut rig = rig().await;
    let folder = repository();
    let project = folder.path();
    let room = tempfile::tempdir().unwrap();
    let copy = room.path().join("slot");
    let installer = rig.bridge.installer();
    installer.install(project).unwrap();
    installer.goes_out_of(project).unwrap();
    copy_of(project, &copy, "task");
    works_in(&mut rig, &copy).await;

    a_session_begins(&rig).await;
    a_turn(&mut rig, "Add coupons").await;
    a_turn(&mut rig, "And a test").await;

    assert!(!project.join(".git/worktrees/slot/usta").exists());
    assert!(!project.join(OWN).exists());
    assert!(!heard_of_a_point(&rig));
}
