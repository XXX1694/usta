use serde_json::{Value, json};

use crate::support::{Rig, rig};

async fn judged(rig: &Rig, tool: &str, input: Value) -> Option<String> {
    let call = json!({ "tool_name": tool, "tool_input": input });
    let (status, body) = rig.hold("BeforeTool", call).await.unwrap();
    match status {
        204 => None,
        200 => {
            let told: Value = serde_json::from_str(&body).unwrap();
            assert_eq!(told["decision"], "deny");
            Some(told["reason"].as_str().unwrap().to_owned())
        }
        other => panic!("{other}: {body}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hook_of_another_agent_hears_a_no_only_to_what_nobody_allowed() {
    let rig = rig().await;
    let push = json!({ "command": "git push --force" });
    let reason = judged(&rig, "run_shell_command", push.clone()).await;
    assert!(reason.is_some_and(|reason| !reason.is_empty()));
    let tests = json!({ "command": "make test" });
    assert_eq!(judged(&rig, "run_shell_command", tests).await, None);
    let file = json!({ "file_path": "/work/harbor_app/a.rs", "content": "a" });
    assert_eq!(judged(&rig, "write_file", file).await, None);

    let speaker = rig.bridge.speaker(rig.session.id);
    speaker.gives("git push --force".to_owned());
    assert_eq!(judged(&rig, "run_shell_command", push.clone()).await, None);
    let other = json!({ "command": "git push --force origin main" });
    assert!(judged(&rig, "run_shell_command", other).await.is_some());
    let elsewhere = json!({ "command": "git push --force", "dir_path": "/work/other" });
    let whole = judged(&rig, "run_shell_command", elsewhere.clone()).await;
    assert!(whole.is_some(), "a yes for here is none for there");
    speaker.gives("cd /work/other && git push --force".to_owned());
    assert_eq!(judged(&rig, "run_shell_command", elsewhere).await, None);
    speaker.takes_back();
    assert!(judged(&rig, "run_shell_command", push).await.is_some());
}
