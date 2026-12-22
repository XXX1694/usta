#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::Arc;

use ade_bridge::Bridge;
use ade_core::{
    BusEvent, BusRecv, BusSubscription, EventBus, Store, TaskSession, TracePayload, spawn_recorder,
};
use ade_devices::DEMO_PHONE;
use ade_mcp::{DemoMachine, Toolbox};
use serde_json::{Value, json};

const TYPE: &str = "mcp__usta__device_type";
const PASSWORD: &str = "e3";

struct Hooks {
    port: u16,
    token: String,
    session: String,
}

impl Hooks {
    fn send(&self, route: &str, event: &str, call: &Value) -> String {
        let mut body = call.clone();
        body["hook_event_name"] = event.into();
        body["session_id"] = "6020c294-1a2b-4c3d-8e9f-001122334455".into();
        let body = body.to_string();
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        write!(
            stream,
            "POST /{route}/{event} HTTP/1.1\r\nHost: usta\r\nConnection: close\r\n\
             Authorization: Bearer {}\r\nx-usta-session: {}\r\nContent-Length: {}\r\n\r\n{body}",
            self.token,
            self.session,
            body.len()
        )
        .unwrap();
        let mut said = String::new();
        let _ = stream.read_to_string(&mut said);
        said
    }
}

fn call(id: &str, reference: &str, text: &str) -> Value {
    json!({
        "tool_name": TYPE,
        "tool_use_id": id,
        "tool_input": { "ref": reference, "text": text },
    })
}

async fn waiting_card(heard: &mut BusSubscription) -> String {
    loop {
        let BusRecv::Event(BusEvent::Trace(event)) = heard.recv().await else {
            continue;
        };
        if let TracePayload::Permission {
            asked: Some(asked), ..
        } = &event.payload
        {
            return asked.shown().to_owned();
        }
    }
}

fn is_written(folder: &Path, words: &str) -> bool {
    std::fs::read_dir(folder).unwrap().any(|file| {
        let bytes = std::fs::read(file.unwrap().path()).unwrap();
        let words = words.as_bytes();
        bytes.windows(words.len()).any(|part| part == words)
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_password_goes_through_hooks_card_and_tool_without_being_written() {
    let (home, folder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let bus = EventBus::new(4_096);
    let toolbox = Toolbox::on(bus.clone(), home.path(), Arc::new(DemoMachine::default()));
    let bridge = Bridge::start_serving(home.path(), bus.clone(), Arc::new(toolbox.clone()))
        .await
        .unwrap();
    let store = Arc::new(Store::open(&folder.path().join("usta.db")).unwrap());
    let recorder = spawn_recorder(Arc::clone(&store), bus.subscribe());
    let session = TaskSession::new("Sign in", "", "/work/harbor_app");
    bus.publish_session(session.clone());
    let hooks = Arc::new(Hooks {
        port: bridge.port(),
        token: bridge.token().to_owned(),
        session: session.id.to_string(),
    });
    toolbox.hand_over(session.id, DEMO_PHONE).unwrap();
    let tree = toolbox
        .call(session.id, "get_accessibility_tree", json!({}))
        .await;
    assert!(tree.text.contains(PASSWORD), "{}", tree.text);

    let mut heard = bus.subscribe();
    let typing = call("toolu_1", PASSWORD, "correct horse");
    let (asking, asked) = (Arc::clone(&hooks), typing.clone());
    tokio::task::spawn_blocking(move || asking.send("ask", "PermissionRequest", &asked));
    let shown = waiting_card(&mut heard).await;
    assert!(shown.contains("password ••••"), "{shown}");
    assert!(!shown.contains("horse"), "{shown}");

    hooks.send("notify", "PreToolUse", &typing);
    let typed = toolbox
        .call(session.id, "device_type", typing["tool_input"].clone())
        .await;
    assert!(!typed.failed, "{}", typed.text);
    let mut done = typing;
    done["tool_response"] = json!([{ "type": "text", "text": typed.text }]);
    hooks.send("notify", "PostToolUse", &done);
    let mut failed = call("toolu_2", PASSWORD, "battery staple");
    failed["error"] = "The device is busy.".into();
    hooks.send("notify", "PostToolUseFailure", &failed);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert!(recorder.flush().await);

    assert!(is_written(folder.path(), "device_type"), "no row at all");
    assert!(!is_written(folder.path(), "horse"));
    assert!(!is_written(folder.path(), "staple"));
}
