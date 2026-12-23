#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_bridge::{HookEvent, HookKind, OBSERVED, StatusLine, file_change};
use serde_json::json;

use support::fixture;

#[test]
fn every_recorded_payload_is_understood() {
    let mut names = Vec::new();
    for step in fixture("edits.jsonl")
        .into_iter()
        .chain(fixture("bash.jsonl"))
    {
        if step.route == "status" {
            let status = StatusLine::parse_text(&step.body.to_string()).unwrap();
            assert!(!status.session_id.is_empty());
            continue;
        }
        let event = HookEvent::parse(step.body).unwrap();
        assert_eq!(event.name, step.event);
        assert!(!event.common.session_id.is_empty());
        assert!(event.common.transcript_path.is_some());
        if event.name != "PostToolBatch" {
            assert_ne!(event.kind, HookKind::Other, "{}", event.name);
        }
        names.push(event.name);
    }
    for expected in [
        "SessionStart",
        "UserPromptSubmit",
        "PreToolUse",
        "PermissionRequest",
        "PostToolUse",
        "Notification",
        "MessageDisplay",
        "Stop",
        "SubagentStop",
        "SessionEnd",
    ] {
        assert!(names.iter().any(|name| name == expected), "{expected}");
    }
}

#[test]
fn every_event_usta_asks_for_has_a_type_of_its_own() {
    for name in OBSERVED {
        let event =
            HookEvent::parse(json!({ "hook_event_name": name, "session_id": "s" })).unwrap();
        assert_ne!(event.kind, HookKind::Other, "{name}");
    }
}

#[test]
fn events_and_fields_from_a_newer_claude_code_do_not_break_parsing() {
    let unknown = HookEvent::parse(json!({
        "hook_event_name": "SomethingNew",
        "session_id": "abc",
        "surprise": { "nested": [1, 2, 3] }
    }))
    .unwrap();
    assert_eq!(unknown.kind, HookKind::Other);
    assert_eq!(unknown.name, "SomethingNew");

    let extended = HookEvent::parse(json!({
        "hook_event_name": "PreToolUse",
        "session_id": "abc",
        "tool_name": "Bash",
        "tool_input": { "command": "ls" },
        "tool_use_id": "toolu_1",
        "effort": { "level": "high" },
        "brand_new_field": true
    }))
    .unwrap();
    let HookKind::PreToolUse(call) = extended.kind else {
        panic!("still a tool call");
    };
    assert_eq!(call.tool_name, "Bash");
    assert_eq!(call.tool_input["command"], "ls");

    assert!(HookEvent::parse(json!({ "session_id": "abc" })).is_err());
    assert!(HookEvent::parse_text("not json").is_err());
}

#[test]
fn a_status_line_without_numbers_yet_gives_no_usage() {
    let early = StatusLine::parse_text(
        r#"{"session_id":"s","model":{"id":"claude-opus-5-5","display_name":"Opus 5.5"},
            "context_window":{"context_window_size":1000000,"used_percentage":null,"current_usage":null}}"#,
    )
    .unwrap();
    assert_eq!(early.context(), None);
    assert_eq!(early.plan(), None);
    assert_eq!(early.line(), "Opus 5.5");

    let later = StatusLine::parse_text(
        r#"{"session_id":"s","model":{"id":"claude-opus-5-5","display_name":""},
            "context_window":{"context_window_size":200000,"used_percentage":31.4,
              "current_usage":{"input_tokens":2,"cache_creation_input_tokens":8000,"cache_read_input_tokens":54798}},
            "rate_limits":{"seven_day":{"used_percentage":45.6}}}"#,
    )
    .unwrap();
    let context = later.context().unwrap();
    assert_eq!(
        (context.used_tokens, context.window_tokens),
        (62_800, 200_000)
    );
    let plan = later.plan().unwrap();
    let told = (plan.five_hour_percent, plan.weekly_percent);
    assert_eq!(told, (None, Some(46)), "nothing was said of five hours");
    assert_eq!(later.line(), "claude-opus-5-5 · 31% context");
}

#[test]
fn a_new_file_counts_every_line_as_added() {
    let change = file_change(
        &json!({ "file_path": "/work/app/src/lib.rs", "content": "one\ntwo\nthree" }),
        &json!({ "type": "create", "filePath": "/work/app/src/lib.rs", "content": "one\ntwo\nthree",
                 "structuredPatch": [], "originalFile": null }),
    );
    assert!(change.created);
    assert_eq!((change.added, change.removed), (3, 0));
    assert_eq!(change.diff, "@@ -0,0 +1,3 @@\n+one\n+two\n+three");

    let rewrite = file_change(
        &json!({ "file_path": "/work/app/a.txt" }),
        &json!({ "type": "update", "filePath": "/work/app/a.txt", "originalFile": "x\ny\n",
                 "structuredPatch": [
                    { "oldStart": 1, "oldLines": 2, "newStart": 1, "newLines": 2, "lines": [" x", "-y", "+z"] },
                    { "oldStart": 9, "oldLines": 1, "newStart": 9, "newLines": 2, "lines": [" k", "+++ plus signs"] }
                 ] }),
    );
    assert!(!rewrite.created);
    assert_eq!((rewrite.added, rewrite.removed), (2, 1));
    assert!(rewrite.diff.contains("@@ -9,1 +9,2 @@"));
}

#[test]
fn a_line_that_starts_with_two_dashes_is_counted_like_any_other() {
    let change = file_change(
        &json!({ "file_path": "/work/app/schema.sql" }),
        &json!({ "type": "update", "filePath": "/work/app/schema.sql", "originalFile": "x",
                 "structuredPatch": [
                    { "oldStart": 4, "oldLines": 3, "newStart": 4, "newLines": 2,
                      "lines": [" select 1;", "--- a comment", "---", "+++i;"] }
                 ] }),
    );
    assert_eq!((change.added, change.removed), (1, 2));
}
