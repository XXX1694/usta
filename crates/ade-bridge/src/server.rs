use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use ade_core::SessionId;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::engine::Step;
use crate::event::HookEvent;
use crate::forwarder::SESSION_HEADER;
use crate::overwrite::replaces_a_file;
use crate::patience::Patience;
use crate::status::StatusLine;
use crate::tools::Tools;

const LOOK_AGAIN: Duration = Duration::from_secs(15);
const BODY_LIMIT: usize = 64 * 1024 * 1024;
const STATUS_PATIENCE: Duration = Duration::from_millis(800);

#[derive(Debug)]
pub(crate) enum Incoming {
    Event {
        session: SessionId,
        event: HookEvent,
    },
    Ask {
        session: SessionId,
        ask: u64,
        event: HookEvent,
        replaces: bool,
        answer: oneshot::Sender<Option<Value>>,
    },
    Abandoned {
        session: SessionId,
        ask: u64,
        expired: bool,
    },
    Status {
        session: SessionId,
        status: Box<StatusLine>,
        line: oneshot::Sender<String>,
    },
    Checked {
        session: SessionId,
        ask: u64,
        step: Step,
    },
}

#[derive(Clone)]
struct Shared {
    token: Arc<str>,
    incoming: mpsc::UnboundedSender<Incoming>,
    asks: Arc<AtomicU64>,
    tools: Option<Arc<dyn Tools>>,
    patience: Duration,
}

pub(crate) async fn serve(
    token: &str,
    incoming: mpsc::UnboundedSender<Incoming>,
    tools: Option<Arc<dyn Tools>>,
    patience: Duration,
) -> std::io::Result<(u16, JoinHandle<()>)> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))).await?;
    let port = listener.local_addr()?.port();
    let shared = Shared {
        token: Arc::from(token),
        incoming,
        asks: Arc::new(AtomicU64::new(1)),
        tools,
        patience,
    };
    let router = Router::new()
        .route("/notify/{event}", post(notify))
        .route("/ask/{event}", post(ask))
        .route("/status/", post(status))
        .route("/status", post(status))
        .route("/call/{tool}", post(call))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(shared);
    let task = tokio::spawn(async move {
        if let Err(error) = axum::serve(listener, router).await {
            tracing::warn!(%error, "the hook endpoint stopped");
        }
    });
    Ok((port, task))
}

fn admitted(shared: &Shared, headers: &HeaderMap) -> Result<SessionId, StatusCode> {
    let given = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    if !given.is_some_and(|given| same(given.as_bytes(), shared.token.as_bytes())) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    headers
        .get(SESSION_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse().ok())
        .ok_or(StatusCode::NO_CONTENT)
}

fn same(left: &[u8], right: &[u8]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
            == 0
}

fn event(name: &str, body: &Bytes) -> Result<HookEvent, StatusCode> {
    let mut payload: Value = serde_json::from_slice(body).map_err(|_| StatusCode::BAD_REQUEST)?;
    if let Some(fields) = payload.as_object_mut() {
        fields
            .entry("hook_event_name")
            .or_insert_with(|| Value::String(name.to_owned()));
    }
    HookEvent::parse(payload).map_err(|_| StatusCode::BAD_REQUEST)
}

async fn notify(
    State(shared): State<Shared>,
    Path(name): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    let session = match admitted(&shared, &headers) {
        Ok(session) => session,
        Err(status) => return status,
    };
    match event(&name, &body) {
        Ok(event) => {
            let _ = shared.incoming.send(Incoming::Event { session, event });
            StatusCode::NO_CONTENT
        }
        Err(status) => status,
    }
}

struct Waiting {
    shared: Shared,
    session: SessionId,
    ask: u64,
    patience: Patience,
    answered: bool,
}

impl Waiting {
    async fn decision(&mut self, mut decided: oneshot::Receiver<Option<Value>>) -> Option<Value> {
        loop {
            let left = self.patience.left();
            if left.is_zero() {
                break;
            }
            let pause = left.min(LOOK_AGAIN);
            if let Ok(told) = tokio::time::timeout(pause, &mut decided).await {
                self.answered = told.is_ok();
                return told.ok().flatten();
            }
        }
        decided.close();
        let told = decided.try_recv();
        self.answered = told.is_ok();
        told.ok().flatten()
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        if !self.answered {
            let _ = self.shared.incoming.send(Incoming::Abandoned {
                session: self.session,
                ask: self.ask,
                expired: self.patience.has_run_out(),
            });
        }
    }
}

async fn ask(
    State(shared): State<Shared>,
    Path(name): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let session = match admitted(&shared, &headers) {
        Ok(session) => session,
        Err(status) => return status.into_response(),
    };
    let event = match event(&name, &body) {
        Ok(event) => event,
        Err(status) => return status.into_response(),
    };
    let replaces = replaces_a_file(&event).await;
    let ask = shared.asks.fetch_add(1, Ordering::Relaxed);
    let (answer, decided) = oneshot::channel();
    let sent = shared.incoming.send(Incoming::Ask {
        session,
        ask,
        event,
        replaces,
        answer,
    });
    if sent.is_err() {
        return StatusCode::NO_CONTENT.into_response();
    }
    let mut waiting = Waiting {
        patience: Patience::starting(shared.patience),
        shared,
        session,
        ask,
        answered: false,
    };
    match waiting.decision(decided).await {
        Some(decision) => (
            [(header::CONTENT_TYPE, "application/json")],
            decision.to_string(),
        )
            .into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}

async fn status(State(shared): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    let session = match admitted(&shared, &headers) {
        Ok(session) => session,
        Err(status) => return status.into_response(),
    };
    let Ok(status) = serde_json::from_slice::<StatusLine>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let fallback = status.line();
    let (line, written) = oneshot::channel();
    let _ = shared.incoming.send(Incoming::Status {
        session,
        status: Box::new(status),
        line,
    });
    match tokio::time::timeout(STATUS_PATIENCE, written).await {
        Ok(Ok(line)) => line.into_response(),
        _ => fallback.into_response(),
    }
}

async fn call(
    State(shared): State<Shared>,
    Path(tool): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let session = match admitted(&shared, &headers) {
        Ok(session) => session,
        Err(status) => return status.into_response(),
    };
    let Some(tools) = shared.tools.clone() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let arguments = if body.is_empty() {
        Value::Object(serde_json::Map::new())
    } else {
        match serde_json::from_slice(&body) {
            Ok(arguments) => arguments,
            Err(_) => return StatusCode::BAD_REQUEST.into_response(),
        }
    };
    let answer = tools.call(session, tool, arguments).await;
    (
        [(header::CONTENT_TYPE, "application/json")],
        answer.to_string(),
    )
        .into_response()
}
