pub mod line;
pub mod phone;
pub mod slow_disk;
pub mod team;

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Bridge, Tools};
use ade_core::{
    BusEvent, BusRecv, BusSubscription, EventBus, EventId, PermissionDecision, TaskSession,
    TraceEvent, TracePayload, UserReply,
};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::task::JoinHandle;

pub type Answered = JoinHandle<(u16, String)>;

pub const PATIENCE: Duration = Duration::from_secs(60);

pub struct Rig {
    pub bridge: Bridge,
    pub bus: EventBus,
    pub session: TaskSession,
    pub heard: BusSubscription,
    pub seen: Vec<BusEvent>,
    pub home: tempfile::TempDir,
}

pub struct Step {
    pub route: String,
    pub event: String,
    pub body: Value,
}

pub fn fixture(name: &str) -> Vec<Step> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| {
            let row: Value = serde_json::from_str(line).unwrap();
            Step {
                route: row["route"].as_str().unwrap().to_owned(),
                event: row["event"].as_str().unwrap().to_owned(),
                body: row["body"].clone(),
            }
        })
        .collect()
}

pub fn hook(event: &str, extra: Value) -> String {
    let mut body = json!({
        "hook_event_name": event,
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": "/work/harbor_app",
        "permission_mode": "default",
    });
    let fields = body.as_object_mut().unwrap();
    for (key, value) in extra.as_object().unwrap() {
        fields.insert(key.clone(), value.clone());
    }
    body.to_string()
}

pub fn by(agent: &str, mut extra: Value) -> Value {
    extra["agent_id"] = agent.into();
    extra["agent_type"] = "general-purpose".into();
    extra
}

pub fn bash(id: &str, command: &str) -> Value {
    json!({
        "tool_name": "Bash",
        "tool_use_id": id,
        "tool_input": { "command": command },
    })
}

pub fn subagent(id: &str) -> Value {
    json!({
        "id": id,
        "type": "subagent",
        "status": "running",
        "description": "Add the sub function",
        "agent_type": "general-purpose",
    })
}

pub fn stop(said: &str, tasks: &[Value]) -> Value {
    json!({
        "stop_hook_active": false,
        "last_assistant_message": said,
        "background_tasks": tasks,
        "session_crons": [],
    })
}

pub fn report(id: &str) -> Value {
    json!({ "prompt": format!(
        "<task-notification>\n<task-id>{id}</task-id>\n<tool-use-id>toolu_launch</tool-use-id>\n\
         <status>completed</status>\n<summary>Agent \"Add the sub function\" finished</summary>\n\
         <result>Added sub &amp; its test.</result>\n</task-notification>"
    ) })
}

pub fn macos_has_looked_at(script: &Path) {
    let ran = loop {
        let mut first = Command::new(script);
        let looked = first.env_remove("USTA_SESSION").stdin(Stdio::null());
        match looked.status() {
            Err(busy) if busy.kind() == ErrorKind::ExecutableFileBusy => std::thread::yield_now(),
            ran => break ran,
        }
    };
    assert!(ran.unwrap().success());
}

pub fn pending_card(event: &BusEvent) -> Option<String> {
    let BusEvent::Trace(trace) = event else {
        return None;
    };
    match &trace.payload {
        TracePayload::Permission {
            request_id,
            decision: None,
            ..
        } => Some(request_id.clone()),
        TracePayload::Question {
            request_id,
            answer: None,
            ..
        } => Some(request_id.clone()),
        _ => None,
    }
}

pub fn waiting_card(event: &BusEvent) -> Option<TraceEvent> {
    match event {
        BusEvent::Trace(trace)
            if matches!(
                trace.payload,
                TracePayload::Permission { decision: None, .. }
            ) =>
        {
            Some(TraceEvent::clone(trace))
        }
        _ => None,
    }
}

pub async fn rig() -> Rig {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(4096);
    let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh")
        .await
        .unwrap();
    rig_on(home, bus, bridge)
}

pub async fn rig_serving(tools: Arc<dyn Tools>) -> Rig {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(4096);
    let bridge = Bridge::start_serving(home.path(), bus.clone(), tools)
        .await
        .unwrap();
    rig_on(home, bus, bridge)
}

pub async fn rig_waiting(patience: Duration) -> Rig {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(4096);
    let bridge = Bridge::start_patient(home.path(), bus.clone(), "/bin/sh", patience)
        .await
        .unwrap();
    rig_on(home, bus, bridge)
}

pub fn rig_on(home: tempfile::TempDir, bus: EventBus, bridge: Bridge) -> Rig {
    let heard = bus.subscribe();
    let session = TaskSession::new("New session", "", "/Users/dev/work/harbor");
    bus.publish_session(session.clone());
    Rig {
        bridge,
        bus,
        session,
        heard,
        seen: Vec::new(),
        home,
    }
}

impl Rig {
    pub fn path(&self, step: &Step) -> String {
        format!("/{}/{}", step.route, step.event)
    }

    pub async fn send(&self, path: &str, body: &str) -> (u16, String) {
        post(
            self.bridge.port().unwrap(),
            path,
            Some(&self.bridge.token()),
            Some(&self.session.id.to_string()),
            body,
        )
        .await
    }

    pub async fn open(&self, path: &str, body: &str) -> TcpStream {
        open(
            self.bridge.port().unwrap(),
            path,
            Some(&self.bridge.token()),
            Some(&self.session.id.to_string()),
            body,
        )
        .await
    }

    pub async fn told(&mut self, event: &str, extra: Value) -> TaskSession {
        let (status, _) = self
            .send(&format!("/notify/{event}"), &hook(event, extra))
            .await;
        assert_eq!(status, 204);
        self.quiet().await;
        self.latest_session()
    }

    pub async fn stops(&mut self, said: &str, tasks: &[Value]) -> (u16, TaskSession) {
        let body = hook("Stop", stop(said, tasks));
        let (status, _) = self.send("/ask/Stop", &body).await;
        self.quiet().await;
        (status, self.latest_session())
    }

    pub fn hold(&self, event: &str, extra: Value) -> Answered {
        let (port, token, session) = (
            self.bridge.port().unwrap(),
            self.bridge.token(),
            self.session.id.to_string(),
        );
        let (path, body) = (format!("/ask/{event}"), hook(event, extra));
        tokio::spawn(async move { post(port, &path, Some(&token), Some(&session), &body).await })
    }

    pub async fn asks(&mut self, extra: Value) -> (Answered, TraceEvent) {
        let request = self.hold("PermissionRequest", extra);
        let card = self.until("the permission card", waiting_card).await;
        self.quiet().await;
        (request, card)
    }

    pub fn allows(&self, card: &TraceEvent) {
        let TracePayload::Permission { request_id, .. } = &card.payload else {
            panic!("not a permission card");
        };
        self.bus.publish_reply(UserReply::Permission {
            session_id: self.session.id,
            request_id: request_id.clone(),
            decision: PermissionDecision::AllowOnce,
            reason: None,
        });
    }

    pub fn row(&self, id: EventId) -> TraceEvent {
        self.rows().into_iter().find(|row| row.id == id).unwrap()
    }

    pub async fn until<T>(
        &mut self,
        what: &str,
        mut pick: impl FnMut(&BusEvent) -> Option<T>,
    ) -> T {
        let waited = tokio::time::timeout(PATIENCE, async {
            loop {
                match self.heard.recv().await {
                    BusRecv::Event(event) => {
                        let picked = pick(&event);
                        self.seen.push(event);
                        if let Some(picked) = picked {
                            return picked;
                        }
                    }
                    BusRecv::Lagged(_) => {}
                    BusRecv::Closed => panic!("the bus closed"),
                }
            }
        })
        .await;
        waited.unwrap_or_else(|_| panic!("timed out waiting for {what}"))
    }

    pub async fn quiet(&mut self) {
        loop {
            match tokio::time::timeout(Duration::from_millis(300), self.heard.recv()).await {
                Ok(BusRecv::Event(event)) => self.seen.push(event),
                Ok(_) => {}
                Err(_) => return,
            }
        }
    }

    pub fn rows(&self) -> Vec<TraceEvent> {
        let mut rows: Vec<TraceEvent> = Vec::new();
        for event in &self.seen {
            if let BusEvent::Trace(trace) = event {
                match rows.iter_mut().find(|row| row.id == trace.id) {
                    Some(row) => *row = TraceEvent::clone(trace),
                    None => rows.push(TraceEvent::clone(trace)),
                }
            }
        }
        rows
    }

    pub fn latest_session(&self) -> TaskSession {
        self.seen
            .iter()
            .rev()
            .find_map(|event| match event {
                BusEvent::Session(session) => Some(TaskSession::clone(session)),
                _ => None,
            })
            .unwrap()
    }
}

pub async fn open(
    port: u16,
    path: &str,
    token: Option<&str>,
    session: Option<&str>,
    body: &str,
) -> TcpStream {
    let bearer = token.map(|token| format!("Bearer {token}"));
    let headers = [
        bearer.as_deref().map(|bearer| ("Authorization", bearer)),
        session.map(|session| ("X-Usta-Session", session)),
    ];
    let headers: Vec<(&str, &str)> = headers.into_iter().flatten().collect();
    open_with(port, path, &headers, body).await
}

pub async fn open_with(port: u16, path: &str, headers: &[(&str, &str)], body: &str) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes()).await.unwrap();
    stream.write_all(body.as_bytes()).await.unwrap();
    stream
}

pub async fn post(
    port: u16,
    path: &str,
    token: Option<&str>,
    session: Option<&str>,
    body: &str,
) -> (u16, String) {
    answer_on(open(port, path, token, session, body).await).await
}

pub async fn answer_on(mut stream: TcpStream) -> (u16, String) {
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await.unwrap();
    let answer = String::from_utf8_lossy(&answer).into_owned();
    let status = answer
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let body = answer
        .split_once("\r\n\r\n")
        .map(|(_, body)| body.to_owned())
        .unwrap_or_default();
    (status, body)
}
