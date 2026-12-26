use ade_core::{
    Asked, AskedKind, BusEvent, PermissionDecision, PermissionMode, TraceEvent, TracePayload,
    UserReply,
};
use serde_json::{Value, json};

use crate::support::{Rig, post, rig};

struct Held {
    card: TraceEvent,
    answer: tokio::task::JoinHandle<(u16, String)>,
}

impl Held {
    fn asked(&self) -> Asked {
        match &self.card.payload {
            TracePayload::Permission { asked, .. } => asked.clone().unwrap(),
            _ => panic!("not a permission"),
        }
    }

    fn detail(&self) -> String {
        match &self.card.payload {
            TracePayload::Permission { detail, .. } => detail.clone(),
            _ => panic!("not a permission"),
        }
    }

    async fn reply(
        self,
        rig: &mut Rig,
        decision: PermissionDecision,
        reason: Option<&str>,
    ) -> (Value, TraceEvent) {
        let TracePayload::Permission { request_id, .. } = &self.card.payload else {
            panic!("not a permission");
        };
        rig.bus.publish_reply(UserReply::Permission {
            session_id: rig.session.id,
            request_id: request_id.clone(),
            decision,
            reason: reason.map(str::to_owned),
        });
        let (status, body) = self.answer.await.unwrap();
        assert_eq!(status, 200, "{body}");
        let body: Value = serde_json::from_str(&body).unwrap();
        let decided = rig
            .until("the decided card", |event| match event {
                BusEvent::Trace(trace) => matches!(
                    trace.payload,
                    TracePayload::Permission {
                        decision: Some(_),
                        ..
                    }
                )
                .then(|| trace.as_ref().clone()),
                _ => None,
            })
            .await;
        (body["hookSpecificOutput"]["decision"].clone(), decided)
    }
}

async fn ask(rig: &mut Rig, tool: &str, input: Value) -> Held {
    ask_with(rig, tool, input, json!([])).await
}

async fn ask_with(rig: &mut Rig, tool: &str, input: Value, suggestions: Value) -> Held {
    let body = json!({
        "session_id": "79cec072-04ff-4f9f-bed4-a146f2aa55be",
        "cwd": "/Users/dev/work/harbor",
        "hook_event_name": "PermissionRequest",
        "tool_name": tool,
        "tool_input": input,
        "permission_suggestions": suggestions,
    })
    .to_string();
    let (port, token, session) = (
        rig.bridge.port().unwrap(),
        rig.bridge.token(),
        rig.session.id.to_string(),
    );
    let answer = tokio::spawn(async move {
        post(
            port,
            "/ask/PermissionRequest",
            Some(&token),
            Some(&session),
            &body,
        )
        .await
    });
    let card = rig
        .until("the permission card", |event| match event {
            BusEvent::Trace(trace) => matches!(
                trace.payload,
                TracePayload::Permission { decision: None, .. }
            )
            .then(|| trace.as_ref().clone()),
            _ => None,
        })
        .await;
    Held { card, answer }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_command_reaches_the_card_whole() {
    let mut rig = rig().await;
    let command = format!(
        "cd build &&\n{}rm -rf ~/work",
        "echo still harmless &&\n".repeat(60)
    );
    let held = ask(
        &mut rig,
        "Bash",
        json!({ "command": command, "dangerouslyDisableSandbox": true }),
    )
    .await;
    let asked = held.asked();
    assert_eq!(asked.kind, AskedKind::Command);
    assert_eq!(asked.text, command);
    assert_eq!(asked.hidden, 0);
    assert_eq!(asked.notes, ["Runs outside the sandbox"]);
    assert!(held.detail().chars().count() <= 400);
    assert!(!held.detail().contains('\n'));

    let (_, decided) = held
        .reply(&mut rig, PermissionDecision::AllowOnce, None)
        .await;
    assert!(matches!(
        decided.payload,
        TracePayload::Permission { asked: None, .. }
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_one_line_form_shows_what_could_hide_a_command() {
    let mut rig = rig().await;
    let held = ask(
        &mut rig,
        "Bash",
        json!({ "command": "echo ok \u{202E}hidden\u{1b}[8m" }),
    )
    .await;
    assert_eq!(held.detail(), "echo ok ⟨U+202E⟩hidden␛[8m");
    rig.quiet().await;
    let attention = rig.latest_session().attention.unwrap();
    assert_eq!(attention, "Wants to run a command");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_shows_the_old_and_the_new_text() {
    let mut rig = rig().await;
    let held = ask(
        &mut rig,
        "Edit",
        json!({
            "file_path": "/work/harbor/lib/total.dart",
            "old_string": "final a = 1;\n-- note\nkeep",
            "new_string": "final a = 2;\n++i\nkeep",
            "replace_all": true,
        }),
    )
    .await;
    let asked = held.asked();
    assert_eq!(asked.kind, AskedKind::Change);
    assert_eq!(asked.path.as_deref(), Some("/work/harbor/lib/total.dart"));
    assert_eq!(
        asked.text,
        "-final a = 1;\n--- note\n+final a = 2;\n+++i\n keep"
    );
    assert_eq!(asked.notes, ["Replaces every occurrence"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn several_edits_are_shown_one_after_another() {
    let mut rig = rig().await;
    let held = ask(
        &mut rig,
        "MultiEdit",
        json!({
            "file_path": "/work/a.rs",
            "edits": [
                { "old_string": "one", "new_string": "uno" },
                { "old_string": "two", "new_string": "dos", "replace_all": true },
            ],
        }),
    )
    .await;
    assert_eq!(
        held.asked().text,
        "@@ edit 1 of 2\n-one\n+uno\n@@ edit 2 of 2, every occurrence\n-two\n+dos"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_write_shows_what_would_be_written() {
    let mut rig = rig().await;
    let held = ask(
        &mut rig,
        "Write",
        json!({ "file_path": "/work/run.sh", "content": "#!/bin/sh\r\nexit 0\n" }),
    )
    .await;
    let asked = held.asked();
    assert_eq!(asked.path.as_deref(), Some("/work/run.sh"));
    assert_eq!(asked.text, "+#!/bin/sh\r\n+exit 0");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_notebook_edit_shows_the_cell_it_writes() {
    let mut rig = rig().await;
    let held = ask(
        &mut rig,
        "NotebookEdit",
        json!({
            "notebook_path": "/work/a.ipynb",
            "cell_id": "c3",
            "new_source": "print(1)",
            "edit_mode": "insert",
        }),
    )
    .await;
    let asked = held.asked();
    assert_eq!(asked.path.as_deref(), Some("/work/a.ipynb"));
    assert_eq!(asked.text, "+print(1)");
    assert_eq!(asked.notes, ["Inserts a cell after c3"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tool_with_several_inputs_shows_all_of_them() {
    let mut rig = rig().await;
    let held = ask(
        &mut rig,
        "mcp__mail__send",
        json!({ "to": "a@example.com", "body": "hi" }),
    )
    .await;
    let asked = held.asked();
    assert_eq!(asked.kind, AskedKind::Input);
    assert!(asked.text.contains("\"to\": \"a@example.com\""));
    assert!(asked.text.contains("\"body\": \"hi\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_is_announced_as_a_plan() {
    let mut rig = rig().await;
    let plan = "## Add unlock\n\n1. Add a port\n2. Add a button";
    let input = json!({ "plan": plan, "planFilePath": "/Users/dev/.claude/plans/x.md" });
    let held = ask(&mut rig, "ExitPlanMode", input.clone()).await;
    let asked = held.asked();
    assert_eq!(asked.kind, AskedKind::Plan);
    assert_eq!(asked.text, plan);
    assert_eq!(asked.path.as_deref(), Some("/Users/dev/.claude/plans/x.md"));
    assert_eq!(held.detail(), "Add unlock");
    assert_eq!(
        asked.always,
        ["accepts every edit without asking for the rest of the session"]
    );
    assert_eq!(held.card.summary, "Plan ready for review");
    rig.quiet().await;
    assert_eq!(
        rig.latest_session().attention.as_deref(),
        Some("Plan ready for review")
    );

    let (decision, _) = held
        .reply(&mut rig, PermissionDecision::AllowAcceptingEdits, None)
        .await;
    assert_eq!(
        decision,
        json!({
            "behavior": "allow",
            "updatedInput": input,
            "updatedPermissions": [
                { "type": "setMode", "mode": "acceptEdits", "destination": "session" }
            ],
        })
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_approved_plan_goes_back_with_its_input_or_claude_code_keeps_asking() {
    let mut rig = rig().await;
    let input = json!({ "plan": "Say hello" });
    let held = ask(&mut rig, "ExitPlanMode", input.clone()).await;
    let (approved, _) = held
        .reply(&mut rig, PermissionDecision::AllowOnce, None)
        .await;
    assert_eq!(
        approved,
        json!({ "behavior": "allow", "updatedInput": input })
    );

    let held = ask(&mut rig, "Bash", json!({ "command": "ls" })).await;
    let (allowed, _) = held
        .reply(&mut rig, PermissionDecision::AllowOnce, None)
        .await;
    assert_eq!(allowed, json!({ "behavior": "allow" }));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_denial_carries_what_the_person_wrote() {
    let mut rig = rig().await;
    let held = ask(&mut rig, "Bash", json!({ "command": "npm install" })).await;
    let (decision, _) = held
        .reply(&mut rig, PermissionDecision::Deny, Some("  use pnpm  "))
        .await;
    assert_eq!(
        decision,
        json!({ "behavior": "deny", "message": "use pnpm" })
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_denial_without_words_keeps_the_usual_message() {
    let mut rig = rig().await;
    let held = ask(&mut rig, "Bash", json!({ "command": "npm install" })).await;
    let (decision, _) = held
        .reply(&mut rig, PermissionDecision::Deny, Some("   "))
        .await;
    assert_eq!(
        decision,
        json!({ "behavior": "deny", "message": "Denied in Usta" })
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_card_carries_what_allow_always_sends() {
    let mut rig = rig().await;
    let suggestions = json!([
        { "type": "setMode", "mode": "acceptEdits", "destination": "session" },
        { "type": "addDirectories", "directories": ["/tmp/notes"], "destination": "session" },
    ]);
    let input = json!({ "file_path": "/tmp/notes/a.txt", "content": "one" });
    let held = ask_with(&mut rig, "Write", input, suggestions.clone()).await;
    assert_eq!(
        held.asked().always,
        [
            "accepts every edit without asking for the rest of the session",
            "lets the agent work in /tmp/notes for the rest of the session",
        ]
    );
    let (decision, _) = held
        .reply(&mut rig, PermissionDecision::AllowAlways, None)
        .await;
    assert_eq!(decision["updatedPermissions"], suggestions);

    let held = ask(&mut rig, "Bash", json!({ "command": "ls" })).await;
    assert!(held.asked().always.is_empty(), "nothing to remember");
    let held = ask(&mut rig, "ExitPlanMode", json!({ "plan": "Say hello" })).await;
    assert_eq!(held.asked().always.len(), 1, "a plan can accept its edits");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_write_over_an_existing_file_says_so() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("old.txt"), "kept by hand").unwrap();
    for (name, notes) in [
        ("old.txt", vec!["Replaces the existing file"]),
        ("new.txt", vec![]),
    ] {
        let input = json!({ "file_path": folder.path().join(name), "content": "one" });
        let held = ask(&mut rig, "Write", input).await;
        assert_eq!(held.asked().notes, notes, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_switch_to_auto_allows_this_and_turns_the_mode_at_once() {
    let mut rig = rig().await;
    let suggestions = json!([{ "type": "addRules", "rules": [{ "toolName": "Bash" }] }]);
    let input = json!({ "command": "cargo test" });
    let held = ask_with(&mut rig, "Bash", input, suggestions).await;
    let (decision, decided) = held
        .reply(&mut rig, PermissionDecision::AllowInAuto, None)
        .await;
    assert_eq!(
        decision.to_string(),
        r#"{"behavior":"allow","updatedPermissions":[{"type":"setMode","mode":"auto","destination":"session"}]}"#,
        "nothing of the suggestions goes along"
    );
    assert!(matches!(
        decided.payload,
        TracePayload::Permission {
            decision: Some(PermissionDecision::AllowInAuto),
            ..
        }
    ));
    rig.quiet().await;
    assert_eq!(rig.latest_session().permission_mode, PermissionMode::Auto);
}
