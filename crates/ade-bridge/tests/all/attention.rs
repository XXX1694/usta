use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, PermissionMode, QuestionAnswer, Settled, TaskSession, TraceEvent,
    TracePayload, UserReply,
};
use serde_json::{Value, json};

use crate::support::{self, Rig, rig};

const WAITING: &str = "Waiting in the terminal";

fn payload(event: &str, extra: Value) -> String {
    let mut body = json!({
        "hook_event_name": event,
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": "/work/harbor_app",
        "permission_mode": "default",
    });
    let fields = body.as_object_mut().unwrap();
    for (key, value) in extra.as_object().unwrap() {
        fields.insert(key.clone(), value.clone());
    }
    body.to_string()
}

fn question(many: bool) -> Value {
    json!({
        "tool_name": "AskUserQuestion",
        "tool_use_id": "toolu_question",
        "tool_input": { "questions": [{
            "question": "Which store?",
            "header": "Store",
            "multiSelect": many,
            "options": [
                { "label": "Keychain", "description": "System keychain" },
                { "label": "File", "description": "A file in the app folder" },
            ],
        }] },
    })
}

fn asked_twice() -> Value {
    let mut twice = question(false);
    let asked = twice["tool_input"]["questions"][0].clone();
    twice["tool_input"]["questions"] = json!([asked.clone(), asked]);
    twice
}

fn open_question(event: &BusEvent) -> Option<TraceEvent> {
    match event {
        BusEvent::Trace(trace)
            if matches!(trace.payload, TracePayload::Question { answer: None, .. }) =>
        {
            Some(TraceEvent::clone(trace))
        }
        _ => None,
    }
}

fn several(places: &[usize]) -> QuestionAnswer {
    QuestionAnswer::Several {
        picks: places.iter().copied().collect(),
    }
}

fn takes_many(row: &TraceEvent) -> bool {
    matches!(row.payload, TracePayload::Question { many: true, .. })
}

fn asked(row: &TraceEvent) -> (String, Vec<String>, Option<QuestionAnswer>) {
    match &row.payload {
        TracePayload::Question {
            request_id,
            options,
            answer,
            ..
        } => (request_id.clone(), options.clone(), *answer),
        _ => panic!("not a question"),
    }
}

async fn told(rig: &mut Rig, event: &str, extra: Value) -> TaskSession {
    let (status, _) = rig
        .send(&format!("/notify/{event}"), &payload(event, extra))
        .await;
    assert_eq!(status, 204);
    rig.quiet().await;
    rig.latest_session()
}

fn held(rig: &Rig, event: &str, extra: Value) -> tokio::task::JoinHandle<(u16, String)> {
    let (port, token, session) = (
        rig.bridge.port().unwrap(),
        rig.bridge.token(),
        rig.session.id.to_string(),
    );
    let (path, body) = (format!("/ask/{event}"), payload(event, extra));
    tokio::spawn(
        async move { support::post(port, &path, Some(&token), Some(&session), &body).await },
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_keeps_the_session_waiting_while_other_events_arrive() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let request = held(&rig, "PermissionRequest", question(false));
    let card = rig.until("the question card", open_question).await;
    let (request_id, options, _) = asked(&card);
    assert_eq!(options, ["Keychain", "File"]);

    let echoed = told(&mut rig, "PreToolUse", question(false)).await;
    assert_eq!(echoed.agent_status, AgentStatus::NeedsYou);
    assert_eq!(echoed.attention.as_deref(), Some("Which store?"));

    let mut nested = json!({
        "agent_id": "agent-7", "agent_type": "Explore",
        "tool_name": "Bash", "tool_use_id": "toolu_nested",
        "tool_input": { "command": "ls" },
    });
    let during = told(&mut rig, "PreToolUse", nested.take()).await;
    assert_eq!(during.agent_status, AgentStatus::NeedsYou);

    rig.bus.publish_reply(UserReply::Question {
        session_id: rig.session.id,
        request_id,
        answer: QuestionAnswer::Chosen { index: 1 },
    });
    let (status, body) = request.await.unwrap();
    assert_eq!(status, 200, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        answer["hookSpecificOutput"]["decision"]["updatedInput"]["answers"]["Which store?"],
        "File"
    );
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_usta_cannot_answer_is_handed_to_the_terminal() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let answered = held(&rig, "PermissionRequest", asked_twice()).await;
    assert_eq!(answered.unwrap(), (204, String::new()));
    rig.quiet().await;
    let card = rig
        .rows()
        .into_iter()
        .find_map(|row| matches!(row.payload, TracePayload::Question { .. }).then(|| asked(&row)));
    let (request_id, options, answer) = card.unwrap();
    assert_eq!((options.len(), answer), (0, None));
    let waiting = rig.latest_session();
    assert_eq!(waiting.agent_status, AgentStatus::NeedsYou);
    assert_eq!(waiting.attention.as_deref(), Some(WAITING));

    rig.bus.publish_reply(UserReply::Question {
        session_id: rig.session.id,
        request_id,
        answer: QuestionAnswer::Chosen { index: 0 },
    });
    let still = told(&mut rig, "PreToolUse", asked_twice()).await;
    assert_eq!(still.agent_status, AgentStatus::NeedsYou);
    let unanswered = rig
        .rows()
        .iter()
        .any(|row| matches!(row.payload, TracePayload::Question { answer: None, .. }));
    assert!(unanswered);

    let mut done = asked_twice();
    done["tool_response"] = json!({ "answers": { "Which store?": "File" } });
    let after = told(&mut rig, "PostToolUse", done).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
    let settled = rig
        .rows()
        .into_iter()
        .find(|row| matches!(row.payload, TracePayload::Question { .. }))
        .map(|row| asked(&row))
        .unwrap();
    assert_eq!(settled.1, ["Keychain", "File"]);
    assert_eq!(settled.2, Some(QuestionAnswer::Chosen { index: 1 }));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_with_several_answers_is_answered_from_the_card() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let request = held(&rig, "PermissionRequest", question(true));
    let card = rig.until("the question card", open_question).await;
    let (request_id, options, _) = asked(&card);
    assert_eq!(options, ["Keychain", "File"]);
    assert!(
        takes_many(&card),
        "the card knows that several may be chosen"
    );
    rig.quiet().await;
    let waiting = rig.latest_session();
    assert_eq!(waiting.attention.as_deref(), Some("Which store?"));

    let session_id = rig.session.id;
    let reply = |answer| UserReply::Question {
        session_id,
        request_id: request_id.clone(),
        answer,
    };
    rig.bus.publish_reply(reply(several(&[])));
    rig.quiet().await;
    assert_eq!(
        asked(&rig.row(card.id)).2,
        None,
        "nothing chosen sends nothing"
    );

    rig.bus.publish_reply(reply(several(&[1, 0])));
    let (status, body) = request.await.unwrap();
    assert_eq!(status, 200, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        answer["hookSpecificOutput"]["decision"]["updatedInput"]["answers"]["Which store?"],
        "Keychain, File"
    );
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
    assert_eq!(asked(&rig.row(card.id)).2, Some(several(&[0, 1])));

    let mut done = question(true);
    done["tool_response"] = json!({ "answers": { "Which store?": "Keychain, File" } });
    told(&mut rig, "PostToolUse", done).await;
    let settled = rig.row(card.id);
    assert_eq!(asked(&settled).2, Some(several(&[0, 1])));
    assert_eq!(settled.settled_by(), Some(Settled::Here));
}

#[tokio::test(flavor = "multi_thread")]
async fn several_answers_given_in_the_terminal_are_read_from_its_one_line() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let request = held(&rig, "PermissionRequest", question(true));
    let card = rig.until("the question card", open_question).await;
    let (request_id, ..) = asked(&card);
    rig.bus.publish_reply(UserReply::Question {
        session_id: rig.session.id,
        request_id,
        answer: QuestionAnswer::Skipped,
    });
    assert_eq!(request.await.unwrap(), (204, String::new()));

    let mut done = question(true);
    done["tool_response"] = json!({ "answers": { "Which store?": "Keychain, File" } });
    let after = told(&mut rig, "PostToolUse", done).await;

    assert_eq!(after.agent_status, AgentStatus::Working);
    let settled = rig.row(card.id);
    let (_, options, answer) = asked(&settled);
    assert_eq!(options, ["Keychain", "File"]);
    assert_eq!(answer, Some(several(&[0, 1])));
    assert_eq!(settled.settled_by(), Some(Settled::Elsewhere));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_update_from_the_window_does_not_hide_a_waiting_permission() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    let request = held(
        &rig,
        "PermissionRequest",
        json!({ "tool_name": "Bash", "tool_input": { "command": "rm -r build" } }),
    );
    rig.until("the permission card", |event| match event {
        BusEvent::Trace(trace) => {
            matches!(trace.payload, TracePayload::Permission { .. }).then_some(())
        }
        _ => None,
    })
    .await;
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::NeedsYou);

    tokio::time::sleep(Duration::from_millis(5)).await;
    let mut stale = rig.session.clone();
    stale.agent_status = AgentStatus::Working;
    stale.permission_mode = PermissionMode::Plan;
    stale.touch();
    rig.bus.publish_session(stale);
    rig.quiet().await;

    let kept = rig.latest_session();
    assert_eq!(kept.agent_status, AgentStatus::NeedsYou);
    assert!(kept.attention.is_some());
    assert_eq!(kept.permission_mode, PermissionMode::Plan);
    request.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_first_event_says_that_claude_code_is_heard() {
    let mut rig = rig().await;
    assert_eq!(rig.session.heard_at, None);
    let started = told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    assert!(started.heard_at.is_some());
    assert_eq!(started.agent_mode, Some(PermissionMode::Default));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_clear_typed_in_the_terminal_is_told_by_session_start() {
    let mut rig = rig().await;
    let started = told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    assert_eq!(started.cleared_at, None);
    let resumed = told(&mut rig, "SessionStart", json!({ "source": "resume" })).await;
    assert_eq!(resumed.cleared_at, None);
    assert!(resumed.counts_from >= started.counts_from && started.counts_from.is_some());
    let compacted = told(&mut rig, "SessionStart", json!({ "source": "compact" })).await;
    assert_eq!(compacted.counts_from, resumed.counts_from);
    let cleared = told(&mut rig, "SessionStart", json!({ "source": "clear" })).await;
    assert!(cleared.cleared_at.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_of_a_large_file_is_not_turned_away() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    let large = "let total = price * amount;\n".repeat(120_000);
    assert!(large.len() > 3 * 1024 * 1024);
    let edited = told(
        &mut rig,
        "PostToolUse",
        json!({
            "tool_name": "Edit",
            "tool_use_id": "toolu_large",
            "tool_input": { "file_path": "/work/harbor_app/lib/totals.dart", "old_string": "a", "new_string": "b" },
            "tool_response": {
                "filePath": "/work/harbor_app/lib/totals.dart",
                "originalFile": large,
                "structuredPatch": [{ "oldStart": 1, "oldLines": 1, "newStart": 1, "newLines": 1, "lines": ["-a", "+b"] }],
            },
        }),
    )
    .await;
    assert_eq!(edited.diff.files, 1);
}

fn shell(command: &str) -> Value {
    json!({
        "tool_name": "Bash",
        "tool_use_id": "toolu_shell",
        "tool_input": { "command": command },
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_window_from_the_shell_is_refused_and_other_commands_pass() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let (status, body) = held(&rig, "PreToolUse", shell("open -a Simulator"))
        .await
        .unwrap();
    assert!(status < 300, "{status} {body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(answer["hookSpecificOutput"]["permissionDecision"], "deny");
    assert!(
        answer["hookSpecificOutput"]["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .contains("device_start")
    );

    let (status, body) = held(
        &rig,
        "PreToolUse",
        shell("adb -s emulator-5554 install a.apk"),
    )
    .await
    .unwrap();
    assert!(status < 300, "{status} {body}");
    assert!(!body.contains("permissionDecision"), "{body}");
    rig.quiet().await;
    assert_ne!(rig.latest_session().agent_status, AgentStatus::NeedsYou);
}
