#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_bridge::{Answering, Asked, Tools};
use ade_core::timeline::event_label;
use ade_core::{RowKind, SessionId, ToolStatus, TracePayload};
use serde_json::{Value, json};

use support::{Rig, rig, rig_serving};

const PHONE: &str = "ios:6388779C-AC1B-4B1F-8657-D314B0FB1CB5";

struct Names;

impl Tools for Names {
    fn call(&self, _: Asked) -> Answering {
        Box::pin(async { json!({ "text": "Done." }) })
    }

    fn names(&self, _: SessionId, tool: &str, _: &Value) -> Option<String> {
        match tool {
            "device_start" => Some("iPhone 17 Pro".to_owned()),
            "device_steps" => Some("Settings on iPhone 17 Pro".to_owned()),
            "device_tap" => Some("Wait".to_owned()),
            _ => None,
        }
    }
}

fn call(tool: &str, id: &str, input: Value) -> Value {
    json!({ "tool_name": tool, "tool_use_id": id, "tool_input": input })
}

fn with(mut call: Value, field: &str, value: Value) -> Value {
    call[field] = value;
    call
}

fn label(rig: &Rig) -> String {
    let row = rig.rows().pop().unwrap();
    event_label(RowKind::Work, &row).text
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_tool_is_told_with_the_names_the_toolbox_knows() {
    let mut rig = rig_serving(Arc::new(Names)).await;
    for (tool, input, during, after) in [
        (
            "mcp__usta__device_start",
            json!({ "device": PHONE }),
            "Starting iPhone 17 Pro",
            "Started iPhone 17 Pro",
        ),
        (
            "mcp__usta__device_steps",
            json!({ "device": PHONE, "steps": [{ "tap": "General" }] }),
            "Tapping through Settings on iPhone 17 Pro",
            "Tapped through Settings on iPhone 17 Pro",
        ),
        (
            "mcp__usta__device_tap",
            json!({ "ref": "e220" }),
            "Tapping Wait",
            "Tapped Wait",
        ),
        (
            "mcp__usta__device_key",
            json!({ "key": "back" }),
            "Pressing Back",
            "Pressed Back",
        ),
        (
            "mcp__usta__get_accessibility_tree",
            json!({}),
            "Reading the screen",
            "Read the screen",
        ),
    ] {
        let asked = call(tool, during, input);
        let session = rig.told("PreToolUse", asked.clone()).await;
        assert_eq!(session.activity.as_deref(), Some(during));
        assert_eq!(label(&rig), during);

        let done = with(asked, "tool_response", json!("Done."));
        rig.told("PostToolUse", done).await;
        assert_eq!(label(&rig), after);
        assert_eq!(rig.rows().pop().unwrap().summary, after);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_tool_that_failed_says_what_was_wanted() {
    let mut rig = rig_serving(Arc::new(Names)).await;
    let asked = call("mcp__usta__device_tap", "toolu_1", json!({ "ref": "e220" }));
    rig.told("PreToolUse", asked.clone()).await;
    let failed = with(asked, "error", json!("The device is busy."));
    rig.told("PostToolUseFailure", failed).await;
    let row = rig.rows().pop().unwrap();
    assert!(
        matches!(&row.payload, TracePayload::Tool { status, .. } if *status == ToolStatus::Failed)
    );
    assert_eq!(row.summary, "Tap Wait");
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_raw_reaches_the_thinking_line() {
    let mut rig = rig().await;
    for (tool, input, during) in [
        (
            "mcp__memory__memory_read",
            json!({ "path": "/repos/2e00/flat.md" }),
            "Memory: read",
        ),
        (
            "mcp__usta__device_start",
            json!({ "device": PHONE }),
            "Starting an iOS simulator",
        ),
        (
            "mcp__usta__open_app",
            json!({ "device": PHONE, "target": "com.apple.Preferences" }),
            "Opening Settings",
        ),
        ("mcp__usta__draw_chart", json!({}), "Drawing a chart"),
        (
            "ToolSearch",
            json!({ "query": "select:mcp__usta__x" }),
            "Getting its tools ready",
        ),
        (
            "Bash",
            json!({ "command": "sleep 9", "description": "Wait for the emulator's load to drop" }),
            "Wait for the emulator's load to drop",
        ),
        (
            "Bash",
            json!({ "command": "flutter test" }),
            "Running flutter test",
        ),
        ("Skill", json!({ "skill": "graphify" }), "Using a skill"),
    ] {
        let session = rig.told("PreToolUse", call(tool, during, input)).await;
        assert_eq!(session.activity.as_deref(), Some(during), "{tool}");
    }
    let rows: Vec<String> = rig.rows().iter().map(|row| row.summary.clone()).collect();
    assert!(
        !rows.iter().any(|row| row.contains("ToolSearch")),
        "{rows:?}"
    );
}
