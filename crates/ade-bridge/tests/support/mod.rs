#![allow(dead_code)]

use std::path::PathBuf;
use std::time::Duration;

use ade_bridge::Bridge;
use ade_core::{BusEvent, BusRecv, BusSubscription, EventBus, TaskSession, TraceEvent};
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub const PATIENCE: Duration = Duration::from_secs(10);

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

pub async fn rig() -> Rig {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(4096);
    let heard = bus.subscribe();
    let bridge = Bridge::start_with(home.path(), bus.clone(), "/bin/sh")
        .await
        .unwrap();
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
            self.bridge.port(),
            path,
            Some(self.bridge.token()),
            Some(&self.session.id.to_string()),
            body,
        )
        .await
    }

    pub async fn open(&self, path: &str, body: &str) -> TcpStream {
        open(
            self.bridge.port(),
            path,
            Some(self.bridge.token()),
            Some(&self.session.id.to_string()),
            body,
        )
        .await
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
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let mut request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\n",
        body.len()
    );
    if let Some(token) = token {
        request.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    if let Some(session) = session {
        request.push_str(&format!("X-Usta-Session: {session}\r\n"));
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
    let mut stream = open(port, path, token, session, body).await;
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
