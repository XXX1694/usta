#![cfg(unix)]

use std::io::Write;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Answering, Asked, Bridge, Doorstep, Forwarder, Tools, call};
use ade_core::{BusEvent, EventBus, TaskSession, TraceKind};
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use crate::support::{PATIENCE, Rig, bash, hook, macos_has_looked_at, rig_on, waiting_card};

struct Echo;

impl Tools for Echo {
    fn call(&self, asked: Asked) -> Answering {
        Box::pin(async move { json!({ "heard": asked.arguments }) })
    }
}

fn socket_in(home: &Path) -> PathBuf {
    home.join("host/bridge.sock")
}

async fn stands(home: &Path, bus: &EventBus) -> Bridge {
    let tools = Arc::new(Echo);
    let bridge = Bridge::start_at_a_socket(&socket_in(home), home, bus.clone(), tools)
        .await
        .unwrap();
    bridge.address().announce().unwrap();
    bridge
}

async fn rig_at_a_socket() -> Rig {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(4096);
    let bridge = stands(home.path(), &bus).await;
    macos_has_looked_at(&bridge.forwarder().script);
    rig_on(home, bus, bridge)
}

fn runs(script: &Path, session: &str, arguments: [&str; 2], body: String) -> JoinHandle<String> {
    let mut command = Command::new(script);
    command.args(arguments).env("USTA_SESSION", session);
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    tokio::task::spawn_blocking(move || {
        let mut child = command.spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(body.as_bytes()).unwrap();
        drop(stdin);
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    })
}

impl Rig {
    fn hears(&self, arguments: [&str; 2], extra: Value) -> JoinHandle<String> {
        let script = &self.bridge.forwarder().script;
        let body = hook(arguments[1], extra);
        runs(script, &self.session.id.to_string(), arguments, body)
    }

    async fn allows_the_next_card(&mut self) {
        let card = self.until("the card", waiting_card).await;
        self.allows(&card);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_reaches_a_host_through_a_socket_and_no_port_is_open() {
    let mut rig = rig_at_a_socket().await;
    let socket = socket_in(rig.home.path());
    assert_eq!(rig.bridge.port(), None);
    let rights = |path: &Path| path.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(rights(&socket), 0o600);
    assert_eq!(rights(socket.parent().unwrap()), 0o700);
    let told = std::fs::read_to_string(&rig.bridge.forwarder().endpoint).unwrap();
    assert_eq!(told.lines().next(), socket.to_str());

    let said = rig.hears(["notify", "UserPromptSubmit"], json!({ "prompt": "Go" }));
    assert_eq!(said.await.unwrap(), "");
    let kind = rig.until("the prompt", |event| match event {
        BusEvent::Trace(row) => Some(row.kind),
        _ => None,
    });
    assert_eq!(kind.await, TraceKind::Prompt);

    let asked = rig.hears(["ask", "PermissionRequest"], bash("toolu_1", "make"));
    rig.allows_the_next_card().await;
    assert!(asked.await.unwrap().contains("\"allow\""));

    let (home, session) = (rig.home.path(), rig.session.id.to_string());
    let given = json!({ "ref": "e25" });
    let answer = call(home, &session, "device_tap", &given, None, PATIENCE).await;
    assert_eq!(answer.unwrap(), json!({ "heard": given }));

    let endpoint = rig.bridge.forwarder().endpoint.clone();
    drop(rig.bridge);
    assert!(!endpoint.exists() && !socket.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_that_waits_is_brought_to_the_next_host_at_the_same_socket() {
    let mut rig = rig_at_a_socket().await;
    let asked = rig.hears(["ask", "PermissionRequest"], bash("toolu_1", "make"));
    let first = rig.until("the card", waiting_card).await;
    let next = stands(rig.home.path(), &rig.bus).await;
    drop(std::mem::replace(&mut rig.bridge, next));
    rig.bus.publish_session(TaskSession::clone(&rig.session));
    let again = rig.until("the card once more", waiting_card).await;
    assert_eq!(again.id, first.id, "one question, one row");
    rig.allows(&again);
    assert!(asked.await.unwrap().contains("\"allow\""));
    let endpoint = &rig.bridge.forwarder().endpoint;
    assert!(
        endpoint.exists(),
        "the old one did not take the new one's place away"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_dead_host_left_does_not_stand_in_the_way() {
    let home = tempfile::tempdir().unwrap();
    let socket = socket_in(home.path());
    std::fs::create_dir_all(socket.parent().unwrap()).unwrap();
    drop(UnixListener::bind(&socket).unwrap());
    assert!(socket.exists());
    let bus = EventBus::new(16);
    let bridge = stands(home.path(), &bus).await;
    assert_eq!(bridge.doorstep(), &Doorstep::Socket(socket));
    for wrong in ["bridge.sock", "/tmp/two\nlines.sock"] {
        let tools = Arc::new(Echo);
        let started = Bridge::start_at_a_socket(Path::new(wrong), home.path(), bus.clone(), tools);
        assert!(started.await.is_err(), "{wrong:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_froze_behind_its_socket_is_left_alone_as_one_behind_a_port() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = Forwarder::at(home.path());
    forwarder.write_script().unwrap();
    macos_has_looked_at(&forwarder.script);
    let socket = home.path().join("frozen.sock");
    let frozen = UnixListener::bind(&socket).unwrap();
    forwarder
        .publish(Doorstep::Socket(socket), "token")
        .unwrap();
    let body = hook("PreToolUse", bash("toolu_1", "make"));
    let said = runs(&forwarder.script, "s-1", ["guard", "PreToolUse"], body);
    let said = tokio::time::timeout(Duration::from_secs(60), said).await;
    assert_eq!(said.unwrap().unwrap(), "");
    assert!(forwarder.stalled().exists());
    drop(frozen);
}
