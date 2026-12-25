#![cfg(unix)]

use std::io::{BufRead as _, BufReader, ErrorKind, Lines, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Answering, Asked, Bridge, Doorstep, Forwarder, Tools, call};
use ade_core::{BusEvent, EventBus, HELD_BY, SessionId, TaskSession, TraceKind};
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use crate::support::{PATIENCE, Rig, bash, hook, macos_has_looked_at, rig_on, waiting_card};

const HOST_AT: &str = "USTA_TEST_HOSTS_A_SOCKET_AT";
const HOST_FOR: &str = "USTA_TEST_HOSTS_A_SOCKET_FOR";
const READY: &str = "the bridge is ready";
const ASKED: &str = "a card waits";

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
    said_by(command, body)
}

fn said_by(mut command: Command, body: String) -> JoinHandle<String> {
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    tokio::task::spawn_blocking(move || {
        let mut child = command.spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        if let Err(error) = stdin.write_all(body.as_bytes()) {
            assert_eq!(
                error.kind(),
                ErrorKind::BrokenPipe,
                "it left without reading"
            );
        }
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

async fn hosts(home: &Path, session: TaskSession) -> ! {
    let bus = EventBus::new(4096);
    let mut heard = bus.queue(|event| waiting_card(event).is_some());
    let _bridge = stands(home, &bus).await;
    bus.publish_session(session);
    println!("{READY}");
    while heard.recv().await.is_some() {
        println!("{ASKED}");
    }
    panic!("the bus closed");
}

fn session_of(id: SessionId) -> TaskSession {
    let mut session = TaskSession::new("Night", "", "/Users/dev/work/harbor");
    session.id = id;
    session
}

fn says(lines: &mut Lines<BufReader<ChildStdout>>, wanted: &str) {
    while !lines.next().unwrap().unwrap().ends_with(wanted) {}
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_of_a_killed_host_is_brought_to_the_next_one_at_the_same_socket() {
    let told = |name: &str| std::env::var(name).ok();
    if let Some((home, session)) = told(HOST_AT).zip(told(HOST_FOR)) {
        hosts(Path::new(&home), session_of(session.parse().unwrap())).await;
    }
    let home = tempfile::tempdir().unwrap();
    let id = SessionId::new();
    let mut host = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg("sockets::a_question_of_a_killed_host_is_brought_to_the_next_one_at_the_same_socket")
        .env(HOST_AT, home.path())
        .env(HOST_FOR, id.to_string())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(host.stdout.take().unwrap()).lines();
    says(&mut lines, READY);
    let script = Forwarder::at(home.path()).script;
    macos_has_looked_at(&script);
    let body = hook("PermissionRequest", bash("toolu_1", "make"));
    let asked = runs(&script, &id.to_string(), ["ask", "PermissionRequest"], body);
    says(&mut lines, ASKED);
    host.kill().unwrap();
    host.wait().unwrap();
    assert!(
        socket_in(home.path()).exists(),
        "a killed host leaves its socket"
    );

    let bus = EventBus::new(4096);
    let bridge = stands(home.path(), &bus).await;
    let mut rig = rig_on(home, bus, bridge);
    rig.session = session_of(id);
    rig.bus.publish_session(rig.session.clone());
    rig.allows_the_next_card().await;
    assert!(asked.await.unwrap().contains("\"allow\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bridge_that_leaves_does_not_take_the_place_of_the_next_one_away() {
    let mut rig = rig_at_a_socket().await;
    let next = stands(rig.home.path(), &rig.bus).await;
    drop(std::mem::replace(&mut rig.bridge, next));
    assert!(rig.bridge.forwarder().endpoint.exists());
    assert!(socket_in(rig.home.path()).exists());
    rig.bus.publish_session(rig.session.clone());
    let asked = rig.hears(["ask", "PermissionRequest"], bash("toolu_1", "make"));
    rig.allows_the_next_card().await;
    assert!(asked.await.unwrap().contains("\"allow\""));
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

fn pass(rig: &Rig) -> String {
    std::fs::read_to_string(&rig.bridge.forwarder().pass).unwrap()
}

async fn is_told_of_it(rig: &Rig) {
    let mut falls = rig.bridge.falls();
    let told = falls.wait_for(|falls| falls.is_misled());
    drop(tokio::time::timeout(PATIENCE, told).await.unwrap());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_socket_that_was_deleted_or_replaced_is_the_hosts_again_with_a_new_key() {
    let mut rig = rig_at_a_socket().await;
    let socket = socket_in(rig.home.path());
    for is_replaced in [false, true] {
        let key = pass(&rig);
        std::fs::remove_file(&socket).unwrap();
        let strangers = is_replaced.then(|| UnixListener::bind(&socket).unwrap());
        is_told_of_it(&rig).await;
        assert_ne!(pass(&rig), key, "whoever listened there has an old key");
        let asked = rig.hears(["ask", "PermissionRequest"], bash("toolu_1", "make"));
        rig.allows_the_next_card().await;
        assert!(asked.await.unwrap().contains("\"allow\""));
        let mut settled = rig.bridge.falls();
        let settled = settled.wait_for(|falls| !falls.is_misled());
        drop(tokio::time::timeout(PATIENCE, settled).await.unwrap());
        drop(strangers);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bridge_that_leaves_takes_only_its_own_socket_along() {
    let home = tempfile::tempdir().unwrap();
    let socket = socket_in(home.path());
    let (old_bus, new_bus) = (EventBus::new(64), EventBus::new(64));
    let old = stands(home.path(), &old_bus).await;
    let tools = Arc::new(Echo);
    let new = Bridge::start_at_a_socket(&socket, home.path(), new_bus, tools);
    let new = new.await.unwrap();
    drop(old);
    assert!(socket.exists(), "the next one stands there already");
    new.address().announce().unwrap();
    let endpoint = std::fs::read_to_string(&new.forwarder().endpoint).unwrap();
    assert_eq!(endpoint.lines().next(), socket.to_str());
    drop(new);
    assert!(!socket.exists());
}

#[tokio::test]
async fn a_folder_that_leads_elsewhere_is_not_stood_in() {
    let (home, others) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let open = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(others.path(), open).unwrap();
    std::os::unix::fs::symlink(others.path(), home.path().join("host")).unwrap();
    let (socket, bus) = (socket_in(home.path()), EventBus::new(64));
    let refused = Bridge::start_at_a_socket(&socket, home.path(), bus, Arc::new(Echo));
    assert!(refused.await.is_err());
    let mode = others.path().metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o755);
    assert!(!others.path().join("bridge.sock").exists());
}

fn script_that_finds(home: &Path, doorstep: Doorstep) -> Forwarder {
    let forwarder = Forwarder::at(home);
    forwarder.write_script().unwrap();
    macos_has_looked_at(&forwarder.script);
    forwarder.publish(doorstep, "a key").unwrap();
    forwarder
}

fn guards(forwarder: &Forwarder, event: &'static str) -> JoinHandle<String> {
    let session = SessionId::new().to_string();
    let body = hook(event, bash("toolu_1", "rm -r build"));
    runs(&forwarder.script, &session, ["guard", event], body)
}

fn answers_once(socket: &Path, answer: &'static str) -> std::thread::JoinHandle<String> {
    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut lines = BufReader::new(stream.try_clone().unwrap());
        let (mut length, mut line) = (0, String::new());
        while lines.read_line(&mut line).unwrap() > 2 {
            let told = line.to_lowercase();
            if let Some(told) = told.strip_prefix("content-length:") {
                length = told.trim().parse().unwrap();
            }
            line.clear();
        }
        let mut body = vec![0; length];
        std::io::Read::read_exact(&mut lines, &mut body).unwrap();
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n",
            answer.len()
        );
        stream.write_all((head + answer).as_bytes()).unwrap();
        String::from_utf8(body).unwrap()
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_crowded_socket_is_knocked_at_again_with_the_whole_call() {
    let home = tempfile::tempdir().unwrap();
    let socket = home.path().join("door");
    drop(UnixListener::bind(&socket).unwrap());
    let forwarder = script_that_finds(home.path(), Doorstep::Socket(socket.clone()));
    let asked = guards(&forwarder, "PreToolUse");
    tokio::time::sleep(Duration::from_millis(300)).await;
    std::fs::remove_file(&socket).unwrap();
    let heard = answers_once(&socket, "no, not this");
    assert_eq!(asked.await.unwrap(), "no, not this");
    let heard: Value = serde_json::from_str(&heard.join().unwrap()).unwrap();
    assert_eq!(heard["tool_input"]["command"], "rm -r build");
}

struct Left {
    _home: tempfile::TempDir,
    forwarder: Forwarder,
    owner: String,
}

impl Left {
    fn at(doorstep: &str) -> Self {
        let mut gone = Command::new("/usr/bin/true").spawn().unwrap();
        let owner = gone.id().to_string();
        gone.wait().unwrap();
        let home = tempfile::tempdir().unwrap();
        let forwarder = script_that_finds(home.path(), Doorstep::Port(4242));
        std::fs::write(&forwarder.endpoint, format!("{doorstep}\n{owner}\n")).unwrap();
        Self {
            _home: home,
            forwarder,
            owner,
        }
    }

    fn by_a_host() -> Self {
        Self::at("/nowhere/bridge.sock")
    }

    async fn says_to(&self, known: &[(&str, &str)], event: &str) -> String {
        let mut command = Command::new(&self.forwarder.script);
        command.args(["guard", event]);
        command.env_remove(SESSION.0).env_remove(HELD_BY);
        command.envs(known.iter().copied());
        let body = hook(event, bash("toolu_1", "rm -r build"));
        said_by(command, body).await.unwrap()
    }

    fn was_waited_for(&self) -> bool {
        self.forwarder
            .endpoint
            .with_extension("gone-guard")
            .exists()
    }
}

const SESSION: (&str, &str) = ("USTA_SESSION", "0194b3f0-0000-7000-8000-000000000001");

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_fell_and_its_agent_no_call_runs_unchecked() {
    let left = Left::by_a_host();
    let its_agent = [SESSION, (HELD_BY, left.owner.as_str())];
    for _ in 0..2 {
        let said = left.says_to(&its_agent, "PreToolUse").await;
        let said: Value = serde_json::from_str(&said).unwrap();
        let said = &said["hookSpecificOutput"];
        assert_eq!(said["permissionDecision"], "deny");
        let why = said["permissionDecisionReason"].as_str().unwrap();
        assert!(why.contains("has stopped"), "{why}");
        assert!(why.contains("open Usta"), "{why}");
    }
    assert_eq!(left.says_to(&its_agent, "SessionStart").await, "");
    std::fs::remove_file(&left.forwarder.endpoint).unwrap();
    let said = left.says_to(&its_agent, "PreToolUse").await;
    assert_eq!(
        said, "",
        "a host that left in order takes its address along"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_fell_and_a_claude_of_the_person_passes_at_once() {
    let left = Left::by_a_host();
    for _ in 0..2 {
        assert_eq!(left.says_to(&[], "PreToolUse").await, "");
        assert!(!left.was_waited_for(), "the hook looked for Usta");
    }
    let held_alone = [(HELD_BY, left.owner.as_str())];
    assert_eq!(left.says_to(&held_alone, "PreToolUse").await, "");
    assert!(!left.was_waited_for(), "the hook looked for Usta");
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_host_that_holds_an_agent_can_leave_it_without_checks() {
    let left = Left::by_a_host();
    assert_eq!(left.says_to(&[SESSION], "PreToolUse").await, "");
    let anothers = [SESSION, (HELD_BY, "1")];
    assert_eq!(left.says_to(&anothers, "PreToolUse").await, "");
    let window = Left::at("4242");
    let its_agent = [SESSION, (HELD_BY, window.owner.as_str())];
    assert_eq!(window.says_to(&its_agent, "PreToolUse").await, "");
}
