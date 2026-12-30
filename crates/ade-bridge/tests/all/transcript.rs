use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use ade_bridge::{Entry, Tail};
use ade_core::{BusEvent, TraceKind, TracePayload};
use serde_json::{Value, json};

use crate::support;
use crate::support::rig;

fn append(path: &Path, text: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

fn said(text: &str, used: u64) -> String {
    let line = json!({
        "type": "assistant",
        "isSidechain": false,
        "message": {
            "role": "assistant",
            "content": [{ "type": "thinking", "thinking": "" }, { "type": "text", "text": text }],
            "usage": { "input_tokens": 4, "cache_creation_input_tokens": 0, "cache_read_input_tokens": used - 4 }
        }
    });
    format!("{line}\n")
}

#[test]
fn only_whole_new_lines_are_read_and_the_rest_waits() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    let mut tail = Tail::from_start(&path);
    assert_eq!(tail.read().unwrap(), []);

    append(
        &path,
        "{\"type\":\"mode\",\"mode\":\"normal\"}\nnot json at all\n",
    );
    append(&path, &said("  I will read the file first.  ", 1_200));
    let half = said("Second thought", 2_000);
    let (start, rest) = half.split_at(40);
    append(&path, start);
    assert_eq!(
        tail.read().unwrap(),
        [
            Entry::Text("I will read the file first.".to_owned()),
            Entry::Usage { used_tokens: 1_200 }
        ]
    );
    assert_eq!(tail.read().unwrap(), []);

    append(&path, rest);
    append(
        &path,
        "{\"type\":\"ai-title\",\"aiTitle\":\"Fix the login form\"}\n",
    );
    let inside_subagent = json!({
        "type": "assistant", "isSidechain": true,
        "message": { "content": [{ "type": "text", "text": "from a subagent" }] }
    });
    append(&path, &format!("{inside_subagent}\n"));
    assert_eq!(
        tail.read().unwrap(),
        [
            Entry::Text("Second thought".to_owned()),
            Entry::Usage { used_tokens: 2_000 },
            Entry::Title("Fix the login form".to_owned())
        ]
    );

    std::fs::write(&path, said("After a rewrite", 10)).unwrap();
    assert_eq!(
        tail.read().unwrap(),
        [
            Entry::Text("After a rewrite".to_owned()),
            Entry::Usage { used_tokens: 10 }
        ]
    );
}

#[test]
fn a_conversation_picked_up_later_skips_what_was_already_said() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    append(&path, &said("Old words", 100));
    let mut tail = Tail::from_end(&path);
    assert_eq!(tail.read().unwrap(), []);
    append(&path, &said("New words", 200));
    assert_eq!(
        tail.read().unwrap(),
        [
            Entry::Text("New words".to_owned()),
            Entry::Usage { used_tokens: 200 }
        ]
    );
}

fn hook(name: &str, transcript: &Path, extra: Value) -> String {
    let mut body = json!({
        "hook_event_name": name,
        "session_id": "0f6c1e9e-1111-4222-8333-444455556666",
        "transcript_path": transcript,
        "cwd": "/Users/dev/work/harbor",
        "permission_mode": "default",
        "model": "claude-opus-5-5",
        "context_window": { "context_window_size": 200_000 }
    });
    for (key, value) in extra.as_object().unwrap() {
        body[key] = value.clone();
    }
    body.to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn without_streamed_messages_the_agent_text_and_usage_come_from_the_transcript() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    let send = async |rig: &support::Rig, name: &str, extra: Value| {
        let status = rig
            .send(&format!("/notify/{name}"), &hook(name, &path, extra))
            .await
            .0;
        assert_eq!(status, 204);
    };

    send(&rig, "SessionStart", json!({ "source": "startup" })).await;
    send(
        &rig,
        "UserPromptSubmit",
        json!({ "prompt": "List the files" }),
    )
    .await;
    append(&path, &said("I will list the files.", 50_000));
    let tool = json!({
        "tool_name": "Bash", "tool_use_id": "toolu_1",
        "tool_input": { "command": "ls", "description": "List files" }
    });
    send(&rig, "PreToolUse", tool.clone()).await;
    let mut finished = tool;
    finished["tool_response"] = json!({ "stdout": "a.txt", "stderr": "", "interrupted": false });
    send(&rig, "PostToolUse", finished).await;
    rig.quiet().await;
    append(&path, &said("There is one file, a.txt.", 60_000));
    append(
        &path,
        "{\"type\":\"ai-title\",\"aiTitle\":\"List project files\"}\n",
    );
    send(
        &rig,
        "Stop",
        json!({ "last_assistant_message": "There is one file, a.txt." }),
    )
    .await;
    send(&rig, "SessionEnd", json!({ "reason": "prompt_input_exit" })).await;
    rig.quiet().await;

    let rows = rig.rows();
    let kinds: Vec<TraceKind> = rows.iter().map(|row| row.kind).collect();
    assert_eq!(
        kinds,
        [
            TraceKind::Prompt,
            TraceKind::Message,
            TraceKind::Command,
            TraceKind::Message
        ]
    );
    let texts: Vec<&str> = rows
        .iter()
        .filter_map(|row| match &row.payload {
            TracePayload::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts,
        [
            "List the files",
            "I will list the files.",
            "There is one file, a.txt."
        ]
    );
    let published = rig
        .seen
        .iter()
        .filter(|event| matches!(event, BusEvent::Trace(trace) if trace.kind == TraceKind::Message))
        .count();
    assert_eq!(published, 2);

    let last = rig.latest_session();
    assert_eq!(last.title, "List project files");
    let context = last.context.unwrap();
    assert_eq!(
        (context.used_tokens, context.window_tokens),
        (60_000, 200_000)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_last_message_that_was_read_before_a_late_hook_is_told_once() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.jsonl");
    let send = async |rig: &support::Rig, name: &str, extra: Value| {
        let body = hook(name, &path, extra);
        let answer = rig.send(&format!("/notify/{name}"), &body).await;
        assert_eq!(answer.0, 204);
    };
    send(&rig, "SessionStart", json!({ "source": "startup" })).await;
    for asked in ["List the files", "Once more"] {
        send(&rig, "UserPromptSubmit", json!({ "prompt": asked })).await;
        append(&path, &said(&format!("Looking: {asked}."), 50_000));
        append(&path, &said("Done.", 60_000));
        let tool = json!({
            "tool_name": "Bash", "tool_use_id": format!("toolu_{asked}"),
            "tool_input": { "command": "ls" }
        });
        send(&rig, "PreToolUse", tool.clone()).await;
        let mut finished = tool;
        finished["tool_response"] = json!({ "stdout": "", "stderr": "", "interrupted": false });
        send(&rig, "PostToolUse", finished).await;
        send(&rig, "Stop", json!({ "last_assistant_message": "Done." })).await;
        rig.quiet().await;
    }
    let rows = rig.rows();
    let said = rows.iter().filter_map(|row| match &row.payload {
        TracePayload::Text { text } if row.kind == TraceKind::Message => Some(text.as_str()),
        _ => None,
    });
    assert_eq!(
        said.collect::<Vec<_>>(),
        [
            "Looking: List the files.",
            "Done.",
            "Looking: Once more.",
            "Done."
        ]
    );
}
