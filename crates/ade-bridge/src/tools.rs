use std::fs;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::time::Duration;

use ade_core::SessionId;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::forwarder::{Forwarder, SESSION_HEADER};

pub const TOOL_USE_HEADER: &str = "x-usta-tool-use";
const LONGEST_ID: usize = 128;

pub type Answering = Pin<Box<dyn Future<Output = Value> + Send>>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Caller {
    pub agent: Option<String>,
    pub kind: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub session: SessionId,
    pub tool: String,
    pub arguments: Value,
    pub tool_use: Option<String>,
}

pub trait Tools: Send + Sync + 'static {
    fn call(&self, asked: Asked) -> Answering;

    fn heard(&self, _session: SessionId, _tool_use: &str, _by: Caller) {}

    fn plan_of(&self, _session: SessionId, _tool: &str, _arguments: &Value) -> Option<String> {
        None
    }

    fn names(&self, _session: SessionId, _tool: &str, _arguments: &Value) -> Option<String> {
        None
    }

    fn types_a_password(&self, _session: SessionId, _arguments: &Value) -> bool {
        false
    }
}

pub(crate) fn as_tool_use(id: &str) -> Option<&str> {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "_-".contains(letter);
    let id = id.trim();
    (!id.is_empty() && id.len() <= LONGEST_ID && id.chars().all(plain)).then_some(id)
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CallError {
    #[error("Usta is not running")]
    NotRunning,
    #[error("Usta did not answer in time")]
    TimedOut,
    #[error("Usta refused the call: {0}")]
    Refused(String),
}

pub async fn call(
    home: &Path,
    session: &str,
    tool: &str,
    arguments: &Value,
    tool_use: Option<&str>,
    patience: Duration,
) -> Result<Value, CallError> {
    let forwarder = Forwarder::at(home);
    let port = fs::read_to_string(&forwarder.endpoint)
        .ok()
        .and_then(|text| text.lines().next()?.trim().parse::<u16>().ok())
        .ok_or(CallError::NotRunning)?;
    let pass = fs::read_to_string(&forwarder.pass).map_err(|_| CallError::NotRunning)?;
    let body = arguments.to_string();
    let named = tool_use
        .and_then(as_tool_use)
        .map(|id| format!("{TOOL_USE_HEADER}: {id}\r\n"))
        .unwrap_or_default();
    let request = format!(
        "POST /call/{tool} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{}\r\n{SESSION_HEADER}: \
         {session}\r\n{named}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: \
         close\r\n\r\n{body}",
        pass.trim(),
        body.len(),
    );
    let exchange = async {
        let mut stream = TcpStream::connect(("127.0.0.1", port))
            .await
            .map_err(|_| CallError::NotRunning)?;
        stream
            .write_all(request.as_bytes())
            .await
            .map_err(|_| CallError::NotRunning)?;
        let mut answer = Vec::new();
        stream
            .read_to_end(&mut answer)
            .await
            .map_err(|error| CallError::Refused(error.to_string()))?;
        Ok(answer)
    };
    let answer = tokio::time::timeout(patience, exchange)
        .await
        .map_err(|_| CallError::TimedOut)??;
    understood(&answer)
}

fn understood(answer: &[u8]) -> Result<Value, CallError> {
    let split = answer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| CallError::Refused("no answer".to_owned()))?;
    let head = String::from_utf8_lossy(&answer[..split]);
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or_default()
        .to_owned();
    if status != "200" {
        return Err(CallError::Refused(format!("status {status}")));
    }
    serde_json::from_slice(&answer[split + 4..])
        .map_err(|error| CallError::Refused(error.to_string()))
}
