#![cfg(unix)]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ade_bridge::{Bridge, Forwarder, Health, Installer};
use ade_core::{
    AgentStatus, BusEvent, BusRecv, BusSubscription, EventBus, PermissionDecision, SessionId,
    TaskSession, TraceEvent, TraceKind, TracePayload, UserReply,
};
use serde_json::{Value, json};

use crate::support::{self, bash, by, hook, rig, waiting_card};

const A_GUARD_WAITS: Duration = Duration::from_secs(4);
const HOST_AT: &str = "USTA_TEST_HOSTS_A_BRIDGE_AT";
const HOST_FOR: &str = "USTA_TEST_HOSTS_A_BRIDGE_FOR";
const READY: &str = "the bridge is ready";
const ASKED: &str = "a card waits";

async fn sent(
    (port, token, session): (u16, String, SessionId),
    route: &str,
    event: &str,
    extra: Value,
) -> (u16, String) {
    let (path, session) = (format!("/{route}/{event}"), session.to_string());
    let body = hook(event, extra);
    support::post(port, &path, Some(&token), Some(&session), &body).await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_killed_in_the_middle_of_a_turn_settles_and_the_others_work_on() {
    let mut rig = rig().await;
    let other = TaskSession::new("Another", "", "/Users/dev/work/other");
    rig.bus.publish_session(other.clone());
    let mut held = Vec::new();
    for session in [rig.session.id, other.id] {
        let line = (rig.bridge.port(), rig.bridge.token().to_owned(), session);
        for (event, extra) in [
            ("UserPromptSubmit", json!({ "prompt": "Go" })),
            ("SubagentStart", by("a1", json!({}))),
            ("PreToolUse", by("a1", bash("toolu_sub", "make"))),
            ("PreToolUse", bash("toolu_main", "sleep 100")),
        ] {
            assert_eq!(sent(line.clone(), "notify", event, extra).await.0, 204);
        }
        let asking = bash("toolu_ask", "rm -r build");
        held.push(tokio::spawn(sent(line, "ask", "PermissionRequest", asking)));
        rig.until("the card", waiting_card).await;
    }
    rig.quiet().await;
    let mut killed = rig
        .seen
        .iter()
        .rev()
        .find_map(|event| match event {
            BusEvent::Session(session) if session.id == rig.session.id => {
                Some(TaskSession::clone(session))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(killed.agent_status, AgentStatus::NeedsYou);
    let before: Vec<TraceEvent> = of(&rig.rows(), other.id);

    killed.agent_status = AgentStatus::Failed;
    killed.activity = Some("The agent was stopped by a signal".to_owned());
    killed.attention = None;
    killed.touch();
    rig.seen.clear();
    rig.bus.publish_session(killed);
    rig.quiet().await;

    assert_eq!(held.remove(0).await.unwrap(), (204, String::new()));
    let rows = of(&rig.rows(), rig.session.id);
    assert_eq!(rows.len(), 3, "two commands and a card: {rows:?}");
    assert!(rows.iter().all(|row| !row.is_running()));
    let cancelled = rows.iter().filter(|row| {
        matches!(row.payload, TracePayload::Permission { decision, .. }
            if decision == Some(PermissionDecision::Cancelled))
    });
    assert_eq!(cancelled.count(), 1);
    let last = rig.latest_session();
    assert_eq!(
        (last.id, last.agent_status),
        (rig.session.id, AgentStatus::Failed)
    );
    assert!(!last.waits_for_subagents);

    assert!(
        of(&rig.rows(), other.id).is_empty(),
        "nothing changed there"
    );
    assert_eq!(before.iter().filter(|row| row.is_running()).count(), 3);
    assert!(!held[0].is_finished());
}

fn of(rows: &[TraceEvent], session: SessionId) -> Vec<TraceEvent> {
    let own = rows.iter().filter(|row| row.session_id == session);
    own.cloned().collect()
}

fn host(home: &Path, session: SessionId) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let bus = EventBus::new(4096);
        let mut heard = bus.subscribe();
        let _bridge = Bridge::start_with(home, bus.clone(), "/bin/sh")
            .await
            .unwrap();
        bus.publish_session(TaskSession::new("Hosted", "", home).with_id(session));
        println!("\n{READY}");
        while let BusRecv::Event(event) = heard.recv().await {
            if waiting_card(&event).is_some() {
                println!("\n{ASKED}");
            }
        }
    });
}

fn script(command: &mut Command, session: SessionId, payload: &[u8]) -> Child {
    let mut child = command
        .env("USTA_SESSION", session.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(payload).unwrap();
    child
}

fn macos_has_looked_at(script: &Path) {
    let mut first = Command::new(script);
    assert!(first.env_remove("USTA_SESSION").status().unwrap().success());
}

fn silent_end(child: Child) -> Duration {
    let began = Instant::now();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let told = [output.stdout, output.stderr].concat();
    assert_eq!(String::from_utf8_lossy(&told), "");
    began.elapsed()
}

#[test]
fn what_hooks_asked_an_usta_that_was_killed_the_next_one_answers() {
    let told = |name: &str| std::env::var(name).ok();
    if let Some((home, session)) = told(HOST_AT).zip(told(HOST_FOR)) {
        return host(Path::new(&home), session.parse().unwrap());
    }
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let session = SessionId::new();
    let mut usta = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture"])
        .arg("killed::what_hooks_asked_an_usta_that_was_killed_the_next_one_answers")
        .env(HOST_AT, home.path())
        .env(HOST_FOR, session.to_string())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let lines = BufReader::new(usta.stdout.take().unwrap()).lines();
    let (tell, news) = mpsc::channel();
    std::thread::spawn(move || {
        lines
            .map_while(Result::ok)
            .all(|line| tell.send(line).is_ok())
    });
    let until = |wanted: &str| while news.recv_timeout(support::PATIENCE).unwrap() != wanted {};
    until(READY);
    let forwarder = Forwarder::at(home.path());
    Installer::new(forwarder.clone())
        .install(project.path())
        .unwrap();
    macos_has_looked_at(&forwarder.script);

    let ask = |command: &str| {
        let payload = hook("PermissionRequest", bash("toolu_ask", command));
        let mut hook = Command::new(&forwarder.script);
        let hook = hook.args(["ask", "PermissionRequest"]);
        script(hook, session, payload.as_bytes())
    };
    let long = ask("make");
    until(ASKED);
    std::thread::sleep(Duration::from_secs(6));
    let fresh = ask("make test");
    until(ASKED);
    usta.kill().unwrap();
    usta.wait().unwrap();

    let left = fs::read_to_string(&forwarder.endpoint).unwrap();
    let port: u16 = left.lines().next().unwrap().parse().unwrap();
    let stranger = TcpListener::bind(("127.0.0.1", port)).unwrap();
    stranger.set_nonblocking(true).unwrap();
    for (mode, event) in [("guard", "PreToolUse"), ("notify", "Stop")] {
        let mut hook = Command::new(&forwarder.script);
        let took = silent_end(script(hook.args([mode, event]), session, b"{}"));
        assert!(took < A_GUARD_WAITS, "{mode}: {took:?}");
    }
    assert!(stranger.accept().is_err(), "the old endpoint was used");
    the_next_usta(home.path(), project.path(), session, [long, fresh]);
}

fn allow(bus: &EventBus, card: &TraceEvent) {
    let TracePayload::Permission { request_id, .. } = &card.payload else {
        panic!("not a permission card");
    };
    bus.publish_reply(UserReply::Permission {
        session_id: card.session_id,
        request_id: request_id.clone(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    });
}

async fn both_are_asked_and_allowed(
    bus: &EventBus,
    heard: &mut BusSubscription,
    waiting: [Child; 2],
) {
    let mut cards = Vec::new();
    while cards.len() < 2 {
        let next = tokio::time::timeout(support::PATIENCE, heard.recv());
        if let BusRecv::Event(event) = next.await.unwrap()
            && let Some(card) = waiting_card(&event)
        {
            allow(bus, &card);
            cards.push(card);
        }
    }
    assert_ne!(cards[0].id, cards[1].id);
    for waiting in waiting {
        let output = tokio::task::spawn_blocking(|| waiting.wait_with_output().unwrap());
        let output = output.await.unwrap();
        assert!(output.status.success() && output.stderr.is_empty());
        let said: Value = serde_json::from_slice(&output.stdout).unwrap();
        let decision = &said["hookSpecificOutput"]["decision"];
        assert_eq!(decision["behavior"], "allow");
    }
}

fn the_next_usta(home: &Path, project: &Path, session: SessionId, waiting: [Child; 2]) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let bus = EventBus::new(4096);
        let mut heard = bus.subscribe();
        let bridge = Bridge::start_with(home, bus.clone(), "/bin/sh")
            .await
            .unwrap();
        bus.publish_session(TaskSession::new("Resumed", "", project).with_id(session));
        both_are_asked_and_allowed(&bus, &mut heard, waiting).await;
        assert_eq!(bridge.installer().health(project), Health::Installed);

        let settings = fs::read(Installer::settings_path(project)).unwrap();
        let settings: Value = serde_json::from_slice(&settings).unwrap();
        let installed = settings["hooks"]["UserPromptSubmit"][0]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .to_owned();
        let payload = hook("UserPromptSubmit", json!({ "prompt": "Still here?" }));
        let mut shell = Command::new("/bin/sh");
        silent_end(script(
            shell.args(["-c", &installed]),
            session,
            payload.as_bytes(),
        ));
        let prompt = async {
            loop {
                if let BusRecv::Event(BusEvent::Trace(row)) = heard.recv().await
                    && row.kind != TraceKind::Permission
                {
                    return row;
                }
            }
        };
        let row = tokio::time::timeout(support::PATIENCE, prompt)
            .await
            .unwrap();
        assert_eq!((row.session_id, row.kind), (session, TraceKind::Prompt));
        assert_eq!(row.summary, "Still here?");
    });
}
