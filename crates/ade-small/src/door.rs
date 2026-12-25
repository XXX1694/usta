use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper::client::conn::http1::handshake;
use hyper::{Method, Request, StatusCode, header};
use hyper_util::rt::TokioIo;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::job::Job;

pub const USUAL_PORT: u16 = 11_434;
const LOOKS_FOR: Duration = Duration::from_millis(300);
const LISTS_FOR: Duration = Duration::from_secs(2);
const LONGEST_ANSWER: usize = 1024 * 1024;
const SMALLEST_MODEL: u64 = 50 * 1024 * 1024;
const IN_THE_CLOUD: &str = "cloud";

#[derive(Debug, thiserror::Error)]
pub enum SmallError {
    #[error("the address is not on this Mac")]
    NotHere,
    #[error("nobody answers on this port")]
    Nobody,
    #[error("no answer in time")]
    Late,
    #[error("the answer was {0}")]
    Refused(StatusCode),
    #[error("the answer cannot be read")]
    Unclear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Door(SocketAddr);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    pub name: String,
    pub bytes: u64,
    pub leaves_this_mac: bool,
}

#[derive(Default, Deserialize)]
struct Listed {
    #[serde(default)]
    models: Vec<Known>,
}

#[derive(Deserialize)]
struct Known {
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    remote_host: Option<String>,
    #[serde(default)]
    remote_model: Option<String>,
}

impl Known {
    fn leaves_this_mac(&self) -> bool {
        let is_said = |said: &Option<String>| said.as_ref().is_some_and(|said| !said.is_empty());
        self.name.ends_with(IN_THE_CLOUD)
            || is_said(&self.remote_host)
            || is_said(&self.remote_model)
            || self.size < SMALLEST_MODEL
    }
}

impl Door {
    pub fn on(port: u16) -> Self {
        Self(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))
    }

    pub fn named(address: &str) -> Result<Self, SmallError> {
        let bare = address.trim();
        let bare = bare.strip_prefix("http://").unwrap_or(bare);
        let bare = bare.trim_end_matches('/');
        let bare = match bare.strip_prefix("localhost") {
            Some(port) => format!("127.0.0.1{port}"),
            None => bare.to_owned(),
        };
        let whole = bare.parse::<SocketAddr>().or_else(|_| {
            let alone = bare.trim_start_matches('[').trim_end_matches(']');
            let address = alone.parse::<IpAddr>();
            address.map(|address| SocketAddr::new(address, USUAL_PORT))
        });
        match whole {
            Ok(address) if address.ip().is_loopback() => Ok(Self(address)),
            _ => Err(SmallError::NotHere),
        }
    }

    pub fn port(&self) -> u16 {
        self.0.port()
    }

    pub async fn is_open(&self) -> bool {
        let asked = self.request(Method::GET, "/api/version", None);
        matches!(timeout(LOOKS_FOR, asked).await, Ok(Ok(_)))
    }

    pub async fn models(&self) -> Result<Vec<Model>, SmallError> {
        let asked = self.request(Method::GET, "/api/tags", None);
        let told = timeout(LISTS_FOR, asked)
            .await
            .map_err(|_| SmallError::Late)??;
        let listed: Listed = serde_json::from_slice(&told).map_err(|_| SmallError::Unclear)?;
        Ok(listed
            .models
            .into_iter()
            .map(|known| Model {
                leaves_this_mac: known.leaves_this_mac(),
                bytes: known.size,
                name: known.name,
            })
            .collect())
    }

    pub async fn ask(&self, model: &str, job: &Job) -> Result<String, SmallError> {
        let asked = async {
            match self.chat(model, job, true).await {
                Err(SmallError::Refused(status)) if status.is_client_error() => {
                    self.chat(model, job, false).await
                }
                told => told,
            }
        };
        let told = timeout(job.patience(), asked)
            .await
            .map_err(|_| SmallError::Late)??;
        job.tidy(&told).ok_or(SmallError::Unclear)
    }

    async fn chat(
        &self,
        model: &str,
        job: &Job,
        names_thinking: bool,
    ) -> Result<String, SmallError> {
        let mut said = json!({
            "model": model,
            "messages": [
                { "role": "system", "content": job.asks_for() },
                { "role": "user", "content": job.text() },
            ],
            "stream": false,
            "keep_alive": "2m",
            "options": { "num_ctx": 8192, "num_predict": 200, "temperature": 0.2 },
        });
        if names_thinking {
            said["think"] = Value::Bool(false);
        }
        let told = self
            .request(Method::POST, "/api/chat", Some(said.to_string()))
            .await?;
        let told: Value = serde_json::from_slice(&told).map_err(|_| SmallError::Unclear)?;
        let text = told["message"]["content"].as_str();
        text.map(str::to_owned).ok_or(SmallError::Unclear)
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<Bytes, SmallError> {
        let stream = TcpStream::connect(self.0)
            .await
            .map_err(|_| SmallError::Nobody)?;
        let (mut sender, connection) = handshake(TokioIo::new(stream))
            .await
            .map_err(|_| SmallError::Unclear)?;
        let running = tokio::spawn(connection);
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, self.0.to_string())
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::CONNECTION, "close")
            .body(Full::new(Bytes::from(body.unwrap_or_default())))
            .map_err(|_| SmallError::Unclear)?;
        let told = async {
            let answer = sender
                .send_request(request)
                .await
                .map_err(|_| SmallError::Unclear)?;
            if answer.status() != StatusCode::OK {
                return Err(SmallError::Refused(answer.status()));
            }
            let body = Limited::new(answer.into_body(), LONGEST_ANSWER);
            let whole = body.collect().await.map_err(|_| SmallError::Unclear)?;
            Ok(whole.to_bytes())
        }
        .await;
        running.abort();
        told
    }
}
