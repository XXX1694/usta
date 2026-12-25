#![cfg(unix)]

use std::path::Path;
use std::time::Duration;

use ade_core::TaskSession;
use serde_json::{Value, json};

use crate::checkpoints::repository;
use crate::support::{Rig, rig};

const MARK: &str = "USTA_LEAK_7f3a9c";

async fn works_in(rig: &mut Rig, folder: &Path) {
    let mut session = TaskSession::clone(&rig.session);
    session.project_root = folder.to_path_buf();
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
}

fn ran(id: &str, command: &str, printed: &str) -> Value {
    json!({
        "tool_name": "Bash",
        "tool_use_id": id,
        "tool_input": { "command": command },
        "tool_response": { "stdout": printed, "stderr": "" },
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_command_prints_of_a_private_file_is_never_told() {
    let mut rig = rig().await;
    let folder = repository();
    std::fs::write(folder.path().join(".gitignore"), ".env\n").unwrap();
    works_in(&mut rig, folder.path()).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    let env = format!("API_KEY={MARK}\n");
    std::fs::write(folder.path().join(".env"), &env).unwrap();
    rig.told("PostToolUse", ran("1", "cat .env", &env)).await;
    rig.told("PostToolUse", ran("2", "echo $API_KEY", MARK))
        .await;
    let read = json!({
        "tool_name": "Read",
        "tool_use_id": "3",
        "tool_input": { "file_path": folder.path().join(".env") },
        "tool_response": { "file": { "content": env } },
    });
    rig.told("PostToolUse", read).await;
    let said = json!({ "last_assistant_message": format!("The key is {MARK}.") });
    rig.told("Stop", said).await;

    let told = format!("{:?}", rig.seen);
    assert!(told.contains("cat .env"), "the command itself is told");
    assert!(!told.contains("USTA_LEAK"), "the key is told");
}
