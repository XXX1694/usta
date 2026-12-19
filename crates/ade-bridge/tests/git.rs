#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::time::Duration;

use ade_core::{AgentStatus, DiffStat, TaskSession};
use serde_json::json;

use support::{Rig, rig};

const AGENT_SESSION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

async fn from_git(rig: &mut Rig, diff: DiffStat) {
    let mut session = rig.latest_session();
    session.branch = Some("feature/login".to_owned());
    session.diff = diff;
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(TaskSession::clone(&session));
    rig.quiet().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn numbers_read_from_git_win_over_counted_edits_and_decide_what_is_left_to_review() {
    let mut rig = rig().await;
    let prompt = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": AGENT_SESSION,
        "prompt": "rename the field",
    });
    rig.send("/notify/UserPromptSubmit", &prompt.to_string())
        .await;
    rig.quiet().await;
    let changed = DiffStat {
        added: 4,
        removed: 2,
        files: 1,
    };
    from_git(&mut rig, changed).await;

    let stop = json!({
        "hook_event_name": "Stop",
        "session_id": AGENT_SESSION,
        "last_assistant_message": "Renamed.",
    });
    let (status, _) = rig.send("/ask/Stop", &stop.to_string()).await;
    assert_eq!(status, 204);
    rig.quiet().await;
    let session = rig.latest_session();
    assert_eq!(session.diff, changed);
    assert_eq!(session.branch.as_deref(), Some("feature/login"));
    assert_eq!(session.agent_status, AgentStatus::ReadyForReview);

    from_git(&mut rig, DiffStat::default()).await;
    let session = rig.latest_session();
    assert_eq!(session.diff, DiffStat::default());
    assert_eq!(session.agent_status, AgentStatus::Idle);

    from_git(&mut rig, changed).await;
    assert_eq!(
        rig.latest_session().agent_status,
        AgentStatus::ReadyForReview
    );
}
