use std::sync::{Arc, Mutex};

use ade_bridge::{Answering, Asked, Tools};
use ade_core::guard::ON_A_PHONE;
use ade_core::{PermissionDecision, SessionId, TracePayload, UserReply};
use serde_json::{Value, json};

use crate::support::{hook, rig_serving};

const PLAN: &str = "On SM G973F\nRemoves com.example.shop with its data";

#[derive(Clone, Default)]
struct Phone(Arc<Mutex<Vec<String>>>);

impl Tools for Phone {
    fn call(&self, asked: Asked) -> Answering {
        self.0.lock().unwrap().push(asked.tool);
        Box::pin(async { json!({ "text": "Done." }) })
    }

    fn plan_of(&self, _: SessionId, tool: &str, _: &Value) -> Option<String> {
        ON_A_PHONE.contains(&tool).then(|| PLAN.to_owned())
    }
}

fn call(tool: &str, input: Value) -> Value {
    json!({
        "tool_name": format!("mcp__usta__{tool}"),
        "tool_use_id": "toolu_1",
        "tool_input": input,
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_deed_on_a_phone_is_asked_about_before_it_runs_and_looking_is_not() {
    let rig = rig_serving(Arc::new(Phone::default())).await;
    for (tool, input, says) in [
        (
            "device_install",
            json!({}),
            "install this app on your phone",
        ),
        ("device_run", json!({}), "run the project on your phone"),
        (
            "device_app",
            json!({ "do": "remove" }),
            "remove this app from your phone",
        ),
        (
            "device_app",
            json!({ "do": "clear_data" }),
            "erase the data of this app",
        ),
        (
            "device_app",
            json!({ "do": "allow", "permission": "CAMERA" }),
            "change what this app may do",
        ),
        ("device_put", json!({}), "put a file into this app"),
        (
            "device_record",
            json!({}),
            "record the screen of your phone",
        ),
    ] {
        let (_, told) = rig
            .send("/ask/PreToolUse", &hook("PreToolUse", call(tool, input)))
            .await;
        let told: Value = serde_json::from_str(&told).unwrap();
        let output = &told["hookSpecificOutput"];
        assert_eq!(output["permissionDecision"], "ask", "{tool}");
        let reason = output["permissionDecisionReason"].as_str().unwrap();
        assert!(reason.contains(says), "{reason}");
    }
    for tool in ["device_logs", "device_link", "device_get"] {
        let looks = hook("PreToolUse", call(tool, json!({})));
        let (_, told) = rig.send("/ask/PreToolUse", &looks).await;
        assert!(!told.contains("permissionDecision"), "{tool}: {told}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_card_says_what_would_change_and_a_no_reaches_no_phone() {
    let phone = Phone::default();
    let mut rig = rig_serving(Arc::new(phone.clone())).await;
    let input = json!({ "do": "remove" });
    let (request, card) = rig.asks(call("device_app", input)).await;
    let TracePayload::Permission {
        request_id,
        asked: Some(asked),
        ..
    } = &card.payload
    else {
        panic!("not a waiting card");
    };
    assert_eq!(asked.shown(), PLAN);
    let wish = asked.wish.as_ref().unwrap();
    assert_eq!(wish.wants(), "Wants to remove this app from your phone");
    assert!(!wish.may_be_allowed_for_good());
    assert!(!wish.may_be_allowed_beside_the_chat());
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id: request_id.clone(),
        decision: PermissionDecision::Deny,
        reason: None,
    });
    let (_, answer) = request.await.unwrap();
    assert!(answer.contains("\"deny\""), "{answer}");
    assert!(phone.0.lock().unwrap().is_empty());
}
