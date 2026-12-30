use ade_bridge::{Common, HookKind, Speaker, ToolCall};
use ade_core::{Guest, TaskSession, TraceKind};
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

fn guest(rig: &mut Rig) -> Speaker {
    let guest = Guest::named("gemini", "Gemini CLI").always_asking(true);
    let folder = rig.session.project_root.clone();
    rig.session = TaskSession::new("Round the total", "", folder).with_guest(guest);
    rig.bus.publish_session(rig.session.clone());
    rig.bridge.speaker(rig.session.id)
}

fn call(tool: &str, input: Value) -> ToolCall {
    ToolCall {
        tool_name: tool.to_owned(),
        tool_input: input,
        tool_use_id: Some("call-1".to_owned()),
        ..ToolCall::default()
    }
}

async fn says(speaker: &Speaker, (message, index): (&str, u32), delta: &str) {
    let kind = HookKind::MessageDisplay {
        turn_id: String::new(),
        message_id: message.to_owned(),
        index,
        last: false,
        delta: delta.to_owned(),
    };
    speaker.tells(Common::default(), kind).await;
}

async fn begins(speaker: &Speaker, prompt: &str) {
    let prompt = prompt.to_owned();
    let kind = HookKind::UserPromptSubmit { prompt };
    speaker.tells(Common::default(), kind).await;
}

async fn ends(speaker: &Speaker, last: &str) {
    let kind = HookKind::Stop {
        last_assistant_message: Some(last.to_owned()),
        stop_hook_active: false,
        background_tasks: Vec::new(),
    };
    speaker.asks(Common::default(), kind).await;
}

fn messages(rig: &Rig) -> Vec<String> {
    let mut rows = rig.rows();
    rows.retain(|row| row.kind == TraceKind::Message);
    rows.into_iter().map(|row| row.summary).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_last_words_of_an_agent_are_told_once_whatever_is_noticed_beside_them() {
    let mut rig = rig().await;
    let speaker = guest(&mut rig);
    begins(&speaker, "Go on").await;
    says(&speaker, ("m1", 0), "It is done.").await;
    speaker.did_unasked(call("Bash", json!({ "command": "make" })));
    ends(&speaker, "It is done.").await;
    rig.quiet().await;
    assert_eq!(messages(&rig), ["It is done."]);

    begins(&speaker, "Read it").await;
    says(&speaker, ("m2", 0), "I read").await;
    let read = call("Read", json!({ "file_path": "/work/key" }));
    let kind = HookKind::PreToolUse(read);
    speaker.tells(Common::default(), kind).await;
    says(&speaker, ("m2", 1), " and it is done.").await;
    ends(&speaker, "I read and it is done.").await;
    rig.quiet().await;
    assert_eq!(messages(&rig), ["It is done.", "I read and it is done."]);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_words_in_the_next_turn_are_told_again() {
    let mut rig = rig().await;
    let speaker = guest(&mut rig);
    begins(&speaker, "Go on").await;
    says(&speaker, ("m1", 0), "Done.").await;
    speaker.did_unasked(call("Bash", json!({ "command": "make" })));
    ends(&speaker, "Done.").await;
    begins(&speaker, "Once more").await;
    ends(&speaker, "Done.").await;
    rig.quiet().await;
    assert_eq!(messages(&rig), ["Done.", "Done."]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_late_piece_joins_its_own_message_after_the_person_wrote_again() {
    let mut rig = rig().await;
    let speaker = guest(&mut rig);
    begins(&speaker, "Go on").await;
    says(&speaker, ("m1", 0), "It is").await;
    begins(&speaker, "Once more").await;
    says(&speaker, ("m1", 1), " done.").await;
    says(&speaker, ("m2", 0), "Again.").await;
    ends(&speaker, "Again.").await;
    rig.quiet().await;
    assert_eq!(messages(&rig), ["It is done.", "Again."]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_yes_of_the_person_lifts_no_refusal_of_a_guard() {
    let rig = rig().await;
    let speaker = rig.bridge.speaker(rig.session.id);
    let window = json!({ "command": "open -a Simulator" });
    let banned = judged(&rig, "run_shell_command", window.clone()).await;
    assert!(banned.is_some(), "the window was never banned");

    speaker.gives("open -a Simulator".to_owned());
    let still = judged(&rig, "run_shell_command", window).await;
    assert!(still.is_some(), "a yes lifted the ban of a window");

    let push = json!({ "command": "git push --force" });
    speaker.gives("git push --force".to_owned());
    assert_eq!(judged(&rig, "run_shell_command", push.clone()).await, None);
    rig.bridge
        .halts()
        .stops(rig.session.id, "the reserve is kept");
    let halted = judged(&rig, "run_shell_command", push).await;
    assert_eq!(halted.as_deref(), Some("the reserve is kept"));
}
