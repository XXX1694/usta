#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use ade_core::{BusEvent, TraceKind, TracePayload};
use serde_json::json;
use support::rig;

const AGENT_SESSION: &str = "d5d92d09-ddc1-400d-973d-c2442a887d76";

#[tokio::test(flavor = "multi_thread")]
async fn a_long_message_sent_as_a_paste_is_recorded_as_the_user_wrote_it() {
    let mut rig = rig().await;
    let prompt = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": AGENT_SESSION,
        "prompt": "\n<pasted_content id=\"56a8\">\nRename the money type.\nKeep the tests green.\n</pasted_content id=\"56a8\">\n",
    });
    rig.send("/notify/UserPromptSubmit", &prompt.to_string())
        .await;
    let asked = rig
        .until("the prompt", |event| match event {
            BusEvent::Trace(trace) if trace.kind == TraceKind::Prompt => Some(trace.clone()),
            _ => None,
        })
        .await;
    rig.quiet().await;

    assert_eq!(asked.summary, "Rename the money type.");
    assert_eq!(
        asked.payload,
        TracePayload::Text {
            text: "Rename the money type.\nKeep the tests green.".to_owned()
        }
    );
    let session = rig.latest_session();
    assert_eq!(session.title, "Rename the money type.");
    assert_eq!(
        session.prompt,
        "Rename the money type.\nKeep the tests green."
    );
}
