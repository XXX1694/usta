use ade_core::{
    AgentStatus, DiffStat, GateResult, GateStatus, HandoffId, HandoffPacket, PermissionDecision,
    PermissionMode, SessionId, Stage, TaskSession, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use serde_json::json;

fn payloads() -> Vec<TracePayload> {
    vec![
        TracePayload::None,
        TracePayload::Text {
            text: "thinking about the auth flow".into(),
        },
        TracePayload::Tool {
            tool: "Read".into(),
            input: json!({ "file_path": "lib/auth_bloc.dart" }),
            output: Some("class AuthBloc {}".into()),
            status: ToolStatus::Completed,
        },
        TracePayload::FileEdit {
            path: "lib/auth_bloc.dart".into(),
            added: 12,
            removed: 4,
            diff: "@@ -1 +1 @@\n-old\n+new".into(),
        },
        TracePayload::Command {
            command: "flutter test".into(),
            exit_code: Some(0),
            output: "14 passed".into(),
        },
        TracePayload::Gate {
            check: "unit tests".into(),
            command: "cargo test".into(),
            status: GateStatus::Failed,
            output: "1 failed".into(),
            ended: None,
        },
        TracePayload::Permission {
            request_id: "req-1".into(),
            tool: "Bash".into(),
            detail: "rm build/".into(),
            asked: None,
            decision: Some(PermissionDecision::AllowOnce),
            settled: None,
        },
        TracePayload::Usage {
            used_tokens: 42_000,
            context_window: 200_000,
        },
        TracePayload::Transition {
            from: Stage::Implementer,
            to: Stage::Gate,
        },
        TracePayload::Handoff {
            handoff_id: HandoffId::new(),
        },
        TracePayload::Device {
            platform: "ios".into(),
            action: "tap".into(),
            detail: "Login".into(),
            capture: Some("/captures/1-failure_capture.png".into()),
        },
        TracePayload::Json {
            value: json!({ "nested": [1, 2, 3] }),
        },
    ]
}

#[test]
fn trace_event_round_trips_through_json_for_every_payload() {
    let session_id = SessionId::new();
    for payload in payloads() {
        let parent = TraceEvent::new(
            session_id,
            Stage::Implementer,
            "Implementer-1",
            TraceKind::ToolCall,
            "parent",
        );
        let event = TraceEvent::new(
            session_id,
            Stage::Implementer,
            "Implementer-1",
            TraceKind::ToolCall,
            "Edit auth_bloc.dart (+12 −4)",
        )
        .with_parent(parent.id)
        .with_payload(payload)
        .finished();

        let text = serde_json::to_string(&event).unwrap();
        let decoded: TraceEvent = serde_json::from_str(&text).unwrap();

        assert_eq!(decoded, event);
        assert_eq!(decoded.parent_id, Some(parent.id));
        assert!(!decoded.is_running());
        assert!(decoded.duration().unwrap().num_milliseconds() >= 0);
    }
}

#[test]
fn enums_serialize_as_snake_case_tags() {
    assert_eq!(serde_json::to_value(Stage::Qa).unwrap(), json!("qa"));
    assert_eq!(
        serde_json::to_value(AgentStatus::NeedsYou).unwrap(),
        json!("needs_you")
    );
    assert_eq!(
        serde_json::to_value(GateStatus::NotRun).unwrap(),
        json!("not_run")
    );
    assert_eq!(
        serde_json::to_value(PermissionMode::AcceptEdits).unwrap(),
        json!("accept_edits")
    );
    assert_eq!(
        serde_json::to_value(TraceKind::StageTransition).unwrap(),
        json!("stage_transition")
    );
    assert_eq!(
        serde_json::to_value(TracePayload::None).unwrap(),
        json!({ "type": "none" })
    );
}

#[test]
fn running_event_has_no_duration() {
    let event = TraceEvent::new(
        SessionId::new(),
        Stage::Gate,
        "Gate",
        TraceKind::GateCheck,
        "cargo check",
    );
    assert!(event.is_running());
    assert_eq!(event.duration(), None);
}

#[test]
fn task_session_round_trips_through_json() {
    let session = TaskSession::new("Add login", "Implement the login screen", "/tmp/project")
        .with_branch("feature/login")
        .with_slot(2)
        .with_stage(Stage::Reviewer)
        .with_agent_status(AgentStatus::ReadyForReview)
        .with_gate_status(GateStatus::Passed)
        .with_permission_mode(PermissionMode::Plan)
        .with_diff(DiffStat {
            added: 184,
            removed: 42,
            files: 7,
        });

    let text = serde_json::to_string(&session).unwrap();
    let decoded: TaskSession = serde_json::from_str(&text).unwrap();

    assert_eq!(decoded, session);
}

#[test]
fn stage_pipeline_is_ordered_and_terminates() {
    let mut walked = vec![Stage::Planner];
    while let Some(next) = walked.last().copied().and_then(Stage::next) {
        walked.push(next);
    }
    assert_eq!(walked, Stage::PIPELINE);
    assert_eq!(Stage::Direct.next(), None);
}

fn sample_packet() -> HandoffPacket {
    HandoffPacket::new(
        SessionId::new(),
        Stage::Gate,
        Stage::Implementer,
        "Add a logout button",
    )
    .with_subtasks(vec!["Add the button".into(), "Wire the bloc event".into()])
    .with_diff("@@ -1 +1 @@\n-a\n+b")
    .with_gate_results(vec![
        GateResult::new("check", "cargo check", GateStatus::Passed)
            .with_exit_code(0)
            .with_output("quiet success output")
            .with_duration_ms(900),
        GateResult::new("tests", "cargo test", GateStatus::Failed)
            .with_exit_code(101)
            .with_output("assertion failed: left == right"),
    ])
    .with_skills(vec!["flutter".into()])
    .with_notes("Second attempt")
    .with_attempt(2)
}

#[test]
fn handoff_packet_round_trips_through_json() {
    let packet = sample_packet();
    let text = serde_json::to_string(&packet).unwrap();
    let decoded: HandoffPacket = serde_json::from_str(&text).unwrap();
    assert_eq!(decoded, packet);
    assert!(!decoded.is_gate_passed());
}

#[test]
fn handoff_prompt_carries_failures_but_not_passing_output() {
    let prompt = sample_packet().render_prompt();

    assert!(prompt.starts_with("# Handoff: Gate → Implementer (attempt 2)"));
    assert!(prompt.contains("1. Add the button"));
    assert!(prompt.contains("2. Wire the bloc event"));
    assert!(prompt.contains("- tests (`cargo test`): Failed"));
    assert!(prompt.contains("assertion failed: left == right"));
    assert!(prompt.contains("- check (`cargo check`): Passed"));
    assert!(!prompt.contains("quiet success output"));
    assert!(prompt.contains("```diff\n@@ -1 +1 @@"));
    assert!(prompt.contains("## Skills\n\nflutter"));
    assert!(prompt.contains("## Notes\n\nSecond attempt"));
}

#[test]
fn empty_handoff_prompt_omits_optional_sections() {
    let packet = HandoffPacket::new(
        SessionId::new(),
        Stage::Planner,
        Stage::Implementer,
        "Do it",
    );
    let prompt = packet.render_prompt();
    assert!(prompt.contains("## Task\n\nDo it"));
    for section in [
        "## Subtasks",
        "## Skills",
        "## Gate results",
        "## Diff",
        "## Notes",
    ] {
        assert!(!prompt.contains(section), "unexpected {section}");
    }
    assert!(packet.is_gate_passed());
}

#[test]
fn question_payloads_and_user_replies_round_trip() {
    let session_id = SessionId::new();
    let question = TraceEvent::new(
        session_id,
        Stage::Planner,
        "Planner",
        TraceKind::Question,
        "How should it be triggered?",
    )
    .with_payload(TracePayload::Question {
        request_id: "question:trigger".to_owned(),
        question: "How should it be triggered?".to_owned(),
        options: vec!["Gesture".to_owned(), "Keyboard shortcut".to_owned()],
        answer: Some(ade_core::QuestionAnswer::Chosen { index: 1 }),
        about: Vec::new(),
        settled: None,
    });
    let text = serde_json::to_string(&question).unwrap();
    assert_eq!(serde_json::from_str::<TraceEvent>(&text).unwrap(), question);
    assert_eq!(
        serde_json::to_value(TraceKind::Subagent).unwrap(),
        json!("subagent")
    );

    let replies = [
        ade_core::UserReply::Permission {
            session_id,
            request_id: "Bash:npm install".to_owned(),
            decision: PermissionDecision::AllowAlways,
            reason: Some("use pnpm".to_owned()),
        },
        ade_core::UserReply::Question {
            session_id,
            request_id: "question:trigger".to_owned(),
            answer: ade_core::QuestionAnswer::Skipped,
        },
        ade_core::UserReply::PermissionMode {
            session_id,
            mode: PermissionMode::Plan,
        },
    ];
    for reply in replies {
        let text = serde_json::to_string(&reply).unwrap();
        assert_eq!(
            serde_json::from_str::<ade_core::UserReply>(&text).unwrap(),
            reply
        );
        assert_eq!(reply.session_id(), session_id);
    }
}

#[test]
fn a_new_session_starts_in_auto_mode() {
    let session = TaskSession::new("Fix the cart", "", "/work/shop");
    assert_eq!(session.permission_mode, PermissionMode::Auto);
}
