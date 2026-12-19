#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{TaskSession, TaskState};
use serde_json::{Value, json};

use support::{Rig, rig};

fn common(event: &str) -> Value {
    json!({
        "hook_event_name": event,
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": "/work/harbor_app",
        "permission_mode": "default",
    })
}

fn with(mut body: Value, extra: Value) -> String {
    let fields = body.as_object_mut().unwrap();
    for (key, value) in extra.as_object().unwrap() {
        fields.insert(key.clone(), value.clone());
    }
    body.to_string()
}

async fn told(rig: &mut Rig, event: &str, extra: Value) -> TaskSession {
    let (status, _) = rig
        .send(&format!("/notify/{event}"), &with(common(event), extra))
        .await;
    assert_eq!(status, 204);
    rig.quiet().await;
    rig.latest_session()
}

fn checklist(session: &TaskSession) -> Vec<(&str, TaskState)> {
    session
        .tasks
        .iter()
        .map(|task| (task.title.as_str(), task.state))
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn created_and_completed_tasks_become_the_checklist() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let first = json!({ "task_id": "1", "task_subject": "Add the unlock button" });
    let second = json!({ "task_id": 2, "task_subject": "Cover it with a widget test" });
    told(&mut rig, "TaskCreated", first.clone()).await;
    let listed = told(&mut rig, "TaskCreated", second).await;
    assert_eq!(
        checklist(&listed),
        [
            ("Add the unlock button", TaskState::Pending),
            ("Cover it with a widget test", TaskState::Pending),
        ]
    );
    assert_eq!(listed.task_progress().done, 0);

    let finished = told(&mut rig, "TaskCompleted", first).await;
    assert_eq!(
        checklist(&finished),
        [
            ("Add the unlock button", TaskState::Done),
            ("Cover it with a widget test", TaskState::Pending),
        ]
    );
    let progress = finished.task_progress();
    assert_eq!((progress.done, progress.total), (1, 2));

    let by_id = told(&mut rig, "TaskCompleted", json!({ "task_id": 2 })).await;
    assert_eq!(by_id.task_progress().done, 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_todo_list_written_by_the_agent_replaces_the_checklist() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    let todos = json!({
        "tool_name": "TodoWrite",
        "tool_use_id": "toolu_todo",
        "tool_input": { "todos": [
            { "content": "Read the login form", "status": "completed" },
            { "content": "Fix the validation", "status": "in_progress" },
            { "content": "Run the tests", "status": "pending" },
        ] },
    });
    let listed = told(&mut rig, "PreToolUse", todos).await;
    assert_eq!(
        checklist(&listed),
        [
            ("Read the login form", TaskState::Done),
            ("Fix the validation", TaskState::InProgress),
            ("Run the tests", TaskState::Pending),
        ]
    );
}
