#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::sync::Arc;

use ade_bridge::{Answering, Asked, Tools};
use ade_core::{
    PermissionDecision, Recorder, SessionId, Store, TraceEvent, TracePayload, UserReply,
    spawn_recorder,
};
use serde_json::{Value, json};

use support::{Rig, hook, rig, rig_serving};

const SECRET: &str = "hunter2-Пароль";
const TYPE: &str = "mcp__usta__device_type";
const RUN: &str = "mcp__usta__scenario_run";

struct Written {
    recorder: Recorder,
    folder: tempfile::TempDir,
}

impl Written {
    fn beside(rig: &Rig) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(&folder.path().join("usta.db")).unwrap());
        store.upsert_session(&rig.session).unwrap();
        let recorder = spawn_recorder(store, rig.bus.subscribe());
        Self { recorder, folder }
    }

    async fn has(&self, words: &str) -> bool {
        assert!(self.recorder.flush().await);
        files_of(self.folder.path())
            .iter()
            .any(|bytes| holds(bytes, words))
    }
}

fn files_of(folder: &Path) -> Vec<Vec<u8>> {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|file| std::fs::read(file.unwrap().path()).unwrap())
        .collect()
}

fn holds(bytes: &[u8], words: &str) -> bool {
    let words = words.as_bytes();
    bytes.windows(words.len()).any(|part| part == words)
}

fn typing(id: &str) -> Value {
    json!({
        "tool_name": TYPE,
        "tool_use_id": id,
        "tool_input": { "ref": "e3", "text": SECRET },
    })
}

fn running(id: &str) -> Value {
    json!({
        "tool_name": RUN,
        "tool_use_id": id,
        "tool_input": {
            "name": "sign-in",
            "devices": ["web"],
            "values": { "password": SECRET, "deep": { "again": [SECRET] } },
        },
    })
}

fn told(rig: &Rig) -> String {
    format!("{:?}", rig.seen)
}

fn shown(card: &TraceEvent) -> String {
    let TracePayload::Permission {
        asked: Some(asked), ..
    } = &card.payload
    else {
        panic!("not a waiting card");
    };
    asked.shown().to_owned()
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_agent_types_is_never_written_down() {
    let mut rig = rig().await;
    let written = Written::beside(&rig);
    for (id, call) in [
        ("toolu_1", typing("toolu_1")),
        ("toolu_2", running("toolu_2")),
    ] {
        rig.told("PreToolUse", call.clone()).await;
        let mut done = call.clone();
        done["tool_response"] = json!([{ "type": "text", "text": "Typed." }]);
        rig.told("PostToolUse", done).await;
        let mut unheard = call.clone();
        unheard["tool_use_id"] = format!("{id}-unheard").into();
        unheard["error"] = "The device is busy.".into();
        rig.told("PostToolUseFailure", unheard).await;
        let mut denied = call;
        denied["tool_use_id"] = format!("{id}-denied").into();
        rig.told("PermissionDenied", denied).await;
    }

    let told = told(&rig);
    assert!(told.contains("e3") && told.contains("sign-in"), "{told}");
    assert!(!told.contains(SECRET), "{told}");
    assert!(written.has("sign-in").await, "nothing was written at all");
    assert!(!written.has(SECRET).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_waiting_card_shows_the_text_and_leaves_nothing_of_it() {
    let mut rig = rig().await;
    let written = Written::beside(&rig);
    for (call, asks) in [
        (typing("toolu_1"), "Allow Usta to type text"),
        (running("toolu_2"), "Allow Usta to start sign-in"),
    ] {
        let (request, card) = rig.asks(call).await;

        assert!(shown(&card).contains(SECRET), "{card:?}");
        let session = rig.latest_session();
        let attention = session.attention.unwrap();
        assert_eq!(attention, asks);
        assert!(!attention.contains(SECRET), "{attention}");
        assert!(!written.has(SECRET).await, "a waiting card was written");

        let TracePayload::Permission { request_id, .. } = &card.payload else {
            panic!("not a card");
        };
        rig.bus.publish_reply(UserReply::Permission {
            session_id: rig.session.id,
            request_id: request_id.clone(),
            decision: PermissionDecision::AllowOnce,
            reason: None,
        });
        let (status, answer) = request.await.unwrap();
        assert_eq!(status, 200);
        assert!(!answer.contains(SECRET), "{answer}");
        rig.quiet().await;
        let row = rig.row(card.id);
        assert!(!format!("{row:?}").contains(SECRET), "{row:?}");
    }
    assert!(!written.has(SECRET).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn two_texts_for_one_field_are_two_calls() {
    let mut rig = rig().await;
    let other = json!({
        "tool_name": TYPE,
        "tool_use_id": "toolu_2",
        "tool_input": { "ref": "e3", "text": "another text" },
    });
    let (_first, first) = rig.asks(typing("toolu_1")).await;
    let (_second, second) = rig.asks(other.clone()).await;

    let mut done = other;
    done["tool_response"] = json!("Typed.");
    let (status, _) = rig
        .send("/notify/PostToolUse", &hook("PostToolUse", done))
        .await;
    assert_eq!(status, 204);
    rig.quiet().await;

    assert!(rig.row(second.id).is_settled());
    assert!(!rig.row(first.id).is_settled());
}

struct Fields;

impl Tools for Fields {
    fn call(&self, _: Asked) -> Answering {
        Box::pin(async { json!({}) })
    }

    fn plan_of(&self, _: SessionId, tool: &str, arguments: &Value) -> Option<String> {
        assert_eq!(tool, "scenario_run");
        let name = arguments["name"].as_str().filter(|name| *name == "Pay")?;
        Some(format!("Scenario {name}\n1. Tap the button \"Buy\""))
    }

    fn types_a_password(&self, _: SessionId, arguments: &Value) -> bool {
        arguments["ref"] == "e3"
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_password_is_shown_as_one_even_while_the_card_waits() {
    let mut rig = rig_serving(Arc::new(Fields)).await;
    let (_waits, card) = rig.asks(typing("toolu_1")).await;
    let text = shown(&card);
    assert!(text.contains("password ••••"), "{text}");
    assert!(!format!("{:?}", rig.seen).contains(SECRET));

    let mut open = typing("toolu_2");
    open["tool_input"]["ref"] = "e4".into();
    let (_waits, card) = rig.asks(open).await;
    assert!(shown(&card).contains(SECRET));
}

fn a_run_of(id: &str, name: &str) -> Value {
    json!({
        "tool_name": RUN,
        "tool_use_id": id,
        "tool_input": { "name": name, "devices": ["web"], "values": { "code": SECRET } },
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn the_card_of_a_run_begins_with_its_steps_and_a_run_without_steps_says_so() {
    let mut rig = rig_serving(Arc::new(Fields)).await;
    let (_waits, card) = rig.asks(a_run_of("toolu_1", "Pay")).await;
    let text = shown(&card);
    assert!(
        text.starts_with("Scenario Pay\n1. Tap the button \"Buy\"\n\n{"),
        "{text}"
    );
    assert!(text.contains(SECRET), "the person sees the values");
    assert!(!serde_json::to_string(&card).unwrap().contains(SECRET));

    let (_waits, card) = rig.asks(a_run_of("toolu_2", "Unknown")).await;
    assert!(shown(&card).starts_with("Usta could not read the steps"));
}
