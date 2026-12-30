use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_bridge::{Answering, Asked, Card, Stands, Tools};
use ade_core::guard::ON_A_PHONE;
use ade_core::{PermissionDecision, SessionId, TracePayload, UserReply};
use serde_json::{Value, json};

use crate::support::{Rig, hook, rig_serving};

const PLAN: &str = "On SM G973F\nRemoves com.example.shop with its data";

#[derive(Clone, Default)]
struct Phone {
    called: Arc<Mutex<Vec<String>>>,
    cards: Arc<Mutex<Vec<Card>>>,
    reads_for: Duration,
    knows_no_errand: bool,
}

impl Phone {
    fn stands(&self) -> Vec<Stands> {
        let cards = self.cards.lock().unwrap();
        cards.iter().map(|card| card.stands).collect()
    }
}

impl Tools for Phone {
    fn call(&self, asked: Asked) -> Answering {
        self.called.lock().unwrap().push(asked.tool);
        Box::pin(async { json!({ "text": "Done." }) })
    }

    fn plan_of(&self, _: SessionId, tool: &str, _: &Value) -> Option<String> {
        std::thread::sleep(self.reads_for);
        ON_A_PHONE.contains(&tool).then(|| PLAN.to_owned())
    }

    fn stands(&self, card: &Card) -> bool {
        self.cards.lock().unwrap().push(card.clone());
        !self.knows_no_errand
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
    assert!(phone.called.lock().unwrap().is_empty());
    assert_eq!(phone.stands(), [Stands::Shown, Stands::Refused]);
}

fn removes() -> Value {
    call("device_app", json!({ "do": "remove" }))
}

async fn asks_first(rig: &Rig) {
    let before = hook("PreToolUse", removes());
    rig.send("/ask/PreToolUse", &before).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_tools_hear_a_yes_only_when_the_person_gave_it() {
    let phone = Phone::default();
    let mut rig = rig_serving(Arc::new(phone.clone())).await;
    asks_first(&rig).await;
    let (request, card) = rig.asks(removes()).await;
    assert_eq!(phone.stands(), [Stands::Shown]);
    rig.allows(&card);
    let (_, answer) = request.await.unwrap();
    assert!(answer.contains("\"allow\""), "{answer}");
    assert_eq!(phone.stands(), [Stands::Shown, Stands::Allowed]);
    for card in phone.cards.lock().unwrap().iter() {
        assert_eq!((card.session, card.plan.as_str()), (rig.session.id, PLAN));
        assert_eq!(card.tool_use.as_deref(), Some("toolu_1"));
        assert_eq!(card.tool, "device_app");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_answered_in_the_terminal_is_no_yes_for_the_tools() {
    let phone = Phone::default();
    let mut rig = rig_serving(Arc::new(phone.clone())).await;
    let (request, _) = rig.asks(removes()).await;
    request.abort();
    let left = async {
        while phone.stands() != [Stands::Shown, Stands::Left] {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    let left = tokio::time::timeout(crate::support::PATIENCE, left).await;
    assert!(left.is_ok(), "{:?}", phone.stands());
}

#[tokio::test(flavor = "multi_thread")]
async fn what_could_not_be_read_in_time_is_refused_and_never_asked() {
    let slow = Phone {
        reads_for: Duration::from_secs(5),
        ..Phone::default()
    };
    let unknown = Phone {
        knows_no_errand: true,
        ..Phone::default()
    };
    for (phone, why) in [(slow, "Try again"), (unknown, PLAN)] {
        let rig = rig_serving(Arc::new(phone.clone())).await;
        let asked = hook("PermissionRequest", removes());
        let (_, answer) = rig.send("/ask/PermissionRequest", &asked).await;
        let answer: Value = serde_json::from_str(&answer).unwrap();
        let decision = &answer["hookSpecificOutput"]["decision"];
        assert_eq!(decision["behavior"], "deny", "{answer}");
        let message = decision["message"].as_str().unwrap();
        assert!(message.contains(why), "{message}");
        assert!(message.contains("was not asked"), "{message}");
        assert!(!phone.stands().contains(&Stands::Allowed));
    }
}
