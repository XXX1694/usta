#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::{Arc, Mutex};

use ade_bridge::Bridge;
use ade_core::{EventBus, SessionId};
use ade_mcp::{Forward, OverBridge, Picture, Proxy, Reply, Toolbox, catalog};
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use serde_json::{Value, json};
use tempfile::TempDir;

use support::{FakeMachine, Notes};

#[derive(Clone, Default)]
struct Recorded {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    named: Arc<Mutex<Vec<Option<String>>>>,
}

impl Forward for Recorded {
    async fn forward(&self, tool: String, arguments: Value, tool_use: Option<String>) -> Reply {
        self.named.lock().unwrap().push(tool_use);
        self.asked.lock().unwrap().push((tool.clone(), arguments));
        match tool.as_str() {
            "device_screenshot" => Reply {
                text: "Screenshot taken for failure_capture.".to_owned(),
                failed: false,
                picture: Some(Picture {
                    mime: "image/png".to_owned(),
                    data: "iVBORwEC".to_owned(),
                }),
            },
            "device_tap" => Reply::refused("there is no element e404"),
            _ => Reply::ok("Noted."),
        }
    }
}

async fn client_of(forward: impl Forward) -> RunningService<RoleClient, ()> {
    let (server_side, client_side) = tokio::io::duplex(256 * 1024);
    tokio::spawn(async move {
        let running = Proxy::new(forward).serve(server_side).await.unwrap();
        let _ = running.waiting().await;
    });
    ().serve(client_side).await.unwrap()
}

async fn ask(
    client: &RunningService<RoleClient, ()>,
    tool: &str,
    arguments: Value,
) -> CallToolResult {
    let arguments = serde_json::from_value(arguments).unwrap();
    client
        .call_tool(CallToolRequestParams::new(tool.to_owned()).with_arguments(arguments))
        .await
        .unwrap()
}

fn text_of(result: &CallToolResult) -> String {
    result.content[0].as_text().unwrap().text.clone()
}

#[tokio::test]
async fn the_catalogue_is_offered_and_calls_are_passed_on_with_their_arguments() {
    let recorded = Recorded::default();
    let client = client_of(recorded.clone()).await;

    let offered: Vec<String> = client
        .list_all_tools()
        .await
        .unwrap()
        .into_iter()
        .map(|tool| tool.name.to_string())
        .collect();
    let catalogue: Vec<String> = catalog::entries()
        .into_iter()
        .map(|entry| entry.name.to_owned())
        .collect();
    assert_eq!(offered, catalogue);
    assert_eq!(offered.len(), 24);
    assert!(offered.contains(&"report_progress".to_owned()));
    for entry in catalog::entries() {
        assert_eq!(entry.input["type"], "object", "{}", entry.name);
        for needed in entry.input["required"].as_array().unwrap() {
            let name = needed.as_str().unwrap();
            assert!(
                entry.input["properties"].get(name).is_some(),
                "{}",
                entry.name
            );
        }
    }

    let noted = ask(
        &client,
        "report_progress",
        json!({ "summary": "Reading the cart" }),
    )
    .await;
    assert_eq!(noted.is_error, Some(false));
    assert_eq!(text_of(&noted), "Noted.");
    let shot = ask(
        &client,
        "device_screenshot",
        json!({ "reason": "failure_capture" }),
    )
    .await;
    let image = shot.content[1].as_image().unwrap();
    assert_eq!(
        (image.mime_type.as_str(), image.data.as_str()),
        ("image/png", "iVBORwEC")
    );
    let refused = ask(&client, "device_tap", json!({ "ref": "e404" })).await;
    assert_eq!(refused.is_error, Some(true));
    assert_eq!(text_of(&refused), "there is no element e404");
    let unknown = client
        .call_tool(CallToolRequestParams::new("make_coffee"))
        .await;
    assert!(unknown.is_err());

    let asked = recorded.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 3);
    assert_eq!(
        asked[0],
        (
            "report_progress".to_owned(),
            json!({ "summary": "Reading the cart" })
        )
    );
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn a_call_travels_from_the_agent_through_the_bridge_to_the_device() {
    let home = TempDir::new().unwrap();
    let bus = EventBus::new(64);
    let notes = Notes::default();
    let machine = Arc::new(FakeMachine {
        notes: notes.clone(),
    });
    let toolbox = Toolbox::on(bus.clone(), home.path(), machine);
    let session = SessionId::new();
    let client = client_of(OverBridge::new(home.path(), &session.to_string())).await;

    let before = ask(&client, "list_devices", json!({})).await;
    assert_eq!(before.is_error, Some(true));
    assert!(text_of(&before).starts_with("Usta is not running"));

    let _bridge = Bridge::start_serving(home.path(), bus, Arc::new(toolbox))
        .await
        .unwrap();
    let opened = ask(
        &client,
        "open_app",
        json!({ "target": "http://localhost:5173", "look": false }),
    )
    .await;
    assert_eq!(opened.is_error, Some(false), "{}", text_of(&opened));
    let read = ask(&client, "get_accessibility_tree", json!({})).await;
    assert_eq!(text_of(&read), "- page \"Cart\"\n  - button \"Pay\" [e7]\n");
    let refused = ask(
        &client,
        "device_screenshot",
        json!({ "reason": "failure_capture" }),
    )
    .await;
    assert_eq!(refused.is_error, Some(true));
    assert!(text_of(&refused).contains("verify_begin"));

    assert_eq!(
        notes.taken(),
        ["start web", "open http://localhost:5173", "tree"]
    );
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn the_id_claude_code_gives_a_call_goes_with_it() {
    let recorded = Recorded::default();
    let client = client_of(recorded.clone()).await;
    let named: CallToolRequestParams = serde_json::from_value(json!({
        "name": "device_tap",
        "arguments": { "ref": "e1" },
        "_meta": { "claudecode/toolUseId": "toolu_01AbC", "progressToken": 2 }
    }))
    .unwrap();
    client.call_tool(named).await.unwrap();
    ask(&client, "device_tap", json!({ "ref": "e1" })).await;
    let named = recorded.named.lock().unwrap().clone();
    assert_eq!(named, [Some("toolu_01AbC".to_owned()), None]);
    client.cancel().await.unwrap();
}
