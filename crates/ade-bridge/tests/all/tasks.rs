use ade_core::{TaskSession, TaskState};
use serde_json::{Value, json};

use crate::support::{Rig, rig};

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

#[tokio::test(flavor = "multi_thread")]
async fn the_steps_of_a_subagent_do_not_replace_the_main_list() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    let list = |items: Value| {
        json!({
            "tool_name": "TodoWrite",
            "tool_use_id": "toolu_todo",
            "tool_input": { "todos": items },
        })
    };
    let main = list(json!([{ "content": "Ship the login form", "status": "in_progress" }]));
    told(&mut rig, "PreToolUse", main).await;
    let first = json!({ "task_id": "1", "task_subject": "Ship the login form" });
    told(&mut rig, "TaskCreated", first).await;

    let of_subagent = |mut extra: Value| {
        extra["agent_id"] = "a0000000000000001".into();
        extra["agent_type"] = "general-purpose".into();
        extra
    };
    let own = of_subagent(list(json!([{ "content": "sleep", "status": "pending" }])));
    told(&mut rig, "PreToolUse", own).await;
    let update = json!({
        "tool_name": "TaskUpdate",
        "tool_use_id": "toolu_update",
        "tool_input": { "taskId": "1", "status": "completed" },
    });
    told(&mut rig, "PreToolUse", of_subagent(update)).await;
    let created = json!({ "task_id": "2", "task_subject": "sleep" });
    told(&mut rig, "TaskCreated", of_subagent(created)).await;
    let done = json!({ "task_id": "1", "task_subject": "Ship the login form" });
    told(&mut rig, "TaskCompleted", of_subagent(done)).await;
    told(&mut rig, "PreCompact", json!({ "trigger": "auto" })).await;
    assert_eq!(
        checklist(&rig.latest_session()),
        [("Ship the login form", TaskState::Pending)]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_request_leaves_the_plan_of_the_last_one_behind() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    told(&mut rig, "UserPromptSubmit", json!({ "prompt": "Ship it" })).await;
    let created = |id: &str, title: &str| json!({ "task_id": id, "task_subject": title });
    for (id, title) in [("1", "Write the form"), ("2", "Test it"), ("3", "Ship it")] {
        told(&mut rig, "TaskCreated", created(id, title)).await;
    }
    let steps = |rig: &Rig| {
        let steps = rig.latest_session().steps_now();
        steps.map(|steps| (steps.done, steps.total))
    };
    let update = |id: &str, status: &str| {
        json!({
            "tool_name": "TaskUpdate",
            "tool_use_id": format!("toolu_{id}_{status}"),
            "tool_input": { "taskId": id, "status": status },
        })
    };
    let quiet = || json!({ "message": "", "notification_type": "auth_success" });
    told(&mut rig, "PreToolUse", update("1", "completed")).await;
    told(&mut rig, "Notification", quiet()).await;
    assert_eq!(steps(&rig), Some((1, 3)));

    let second = json!({ "prompt": "What does the form send?" });
    told(&mut rig, "UserPromptSubmit", second).await;
    assert_eq!(steps(&rig), None, "nobody speaks of the plan any more");
    assert_eq!(
        checklist(&rig.latest_session()),
        [
            ("Test it", TaskState::Pending),
            ("Ship it", TaskState::Pending)
        ],
        "what is left of it is not forgotten"
    );

    told(&mut rig, "PreToolUse", update("2", "in_progress")).await;
    told(&mut rig, "PreToolUse", update("3", "deleted")).await;
    told(&mut rig, "TaskCreated", created("4", "Tell the team")).await;
    assert_eq!(steps(&rig), Some((0, 2)), "nothing done before counts");
}
