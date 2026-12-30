mod asking;
mod before;
mod body;
mod gate;
mod given;
mod hearing;
mod looks;
mod moving;
mod noting;
mod passed;

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use ade_core::{Can, SessionId};
use axum::Router;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::serve::Listener;
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};

use crate::doorstep::Bound;
use crate::engine::{Calling, Step, Told};
use crate::event::{HookEvent, ToolCall};
use crate::forwarder::SESSION_HEADER;
use crate::guards::Guards;
use crate::key::Key;
use crate::loaded::LoadedRules;
use crate::phone::phone_in;
use crate::status::StatusLine;
use crate::tools::{Asked, TOOL_USE_HEADER, Tools, as_tool_use};
use crate::visit::{AskId, Visit};
use gate::{Gate, Leaves, Shown};
use given::Given;
use moving::Moving;
use passed::Passed;

const BODY_LIMIT: usize = 64 * 1024 * 1024;
const STATUS_PATIENCE: Duration = Duration::from_millis(800);
const LONGEST_SILENCE_OF_THE_ENGINE: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, Default)]
pub(crate) struct Looked {
    pub(crate) replaces: bool,
    pub(crate) is_password: bool,
    pub(crate) plan: Option<String>,
    pub(crate) private: Option<String>,
    pub(crate) is_refused: bool,
    pub(crate) may_be_shown: bool,
    pub(crate) calling: Option<Arc<Calling>>,
    pub(crate) passed: Option<Arc<Calling>>,
}

#[derive(Debug)]
pub(crate) enum Incoming {
    Event {
        session: SessionId,
        event: HookEvent,
        passed: Option<Arc<Calling>>,
    },
    Ask {
        session: SessionId,
        visit: Visit,
        event: HookEvent,
        looked: Looked,
        answer: oneshot::Sender<Option<Value>>,
    },
    Abandoned {
        session: SessionId,
        visit: Visit,
        expired: bool,
    },
    Status {
        session: SessionId,
        status: Box<StatusLine>,
        line: oneshot::Sender<String>,
    },
    Thinks {
        session: SessionId,
        thought: String,
        text: String,
    },
    Unasked {
        session: SessionId,
        call: ToolCall,
    },
    AsksOddly {
        session: SessionId,
        what: String,
    },
    Can {
        session: SessionId,
        can: Box<Can>,
    },
    Checked {
        session: SessionId,
        run: u64,
        step: Step,
    },
    Files {
        session: SessionId,
        told: Told,
    },
    AreYouThere {
        session: Option<SessionId>,
        answer: oneshot::Sender<()>,
    },
    Everybody(oneshot::Sender<()>),
    #[cfg(test)]
    Fall(Option<SessionId>),
    #[cfg(test)]
    Hang(Option<SessionId>),
}

impl Incoming {
    pub(crate) fn session(&self) -> Option<SessionId> {
        match self {
            Incoming::Event { session, .. }
            | Incoming::Ask { session, .. }
            | Incoming::Abandoned { session, .. }
            | Incoming::Status { session, .. }
            | Incoming::Thinks { session, .. }
            | Incoming::Unasked { session, .. }
            | Incoming::AsksOddly { session, .. }
            | Incoming::Can { session, .. }
            | Incoming::Checked { session, .. }
            | Incoming::Files { session, .. } => Some(*session),
            Incoming::AreYouThere { session, .. } => *session,
            Incoming::Everybody(_) => None,
            #[cfg(test)]
            Incoming::Fall(session) | Incoming::Hang(session) => *session,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Shared {
    key: Key,
    incoming: mpsc::UnboundedSender<Incoming>,
    guards: Arc<Guards>,
    visits: Arc<AtomicU64>,
    tools: Option<Arc<dyn Tools>>,
    patience: Duration,
    given: Given,
    passed: Passed,
    prefs: Arc<std::path::Path>,
    loaded: Option<LoadedRules>,
}

impl Shared {
    pub(crate) fn new(
        key: Key,
        incoming: mpsc::UnboundedSender<Incoming>,
        guards: Guards,
        tools: Option<Arc<dyn Tools>>,
        patience: Duration,
        prefs: &std::path::Path,
    ) -> Self {
        Self {
            key,
            incoming,
            guards: Arc::new(guards),
            visits: Arc::default(),
            tools,
            patience,
            given: Given::default(),
            passed: Passed::default(),
            prefs: Arc::from(prefs),
            loaded: None,
        }
    }

    fn comes_first(&self, name: Option<&str>, event: &HookEvent) -> Visit {
        let number = self.next();
        let ask = AskId::given(name, number, event);
        Visit { ask, number }
    }

    fn comes_again(&self, last: &Visit) -> Visit {
        Visit {
            ask: last.ask.clone(),
            number: self.next(),
        }
    }

    fn next(&self) -> u64 {
        self.visits.fetch_add(1, Ordering::Relaxed)
    }

    pub(crate) fn takes(&self, incoming: Incoming) {
        let _ = self.incoming.send(incoming);
    }
}

pub(crate) struct Door {
    bound: Bound,
    shared: Shared,
}

async fn serves<L>(listener: L, shared: Shared) -> io::Result<()>
where
    L: Listener,
    L::Io: Leaves,
{
    let routes = routes(shared).into_make_service_with_connect_info::<Shown>();
    axum::serve(Gate::before(listener), routes).await
}

impl Door {
    pub(crate) fn over(bound: Bound, shared: Shared) -> Self {
        Self { bound, shared }
    }

    pub(crate) fn serve(&self) -> impl Future<Output = ()> + Send + use<> {
        let (bound, shared) = (self.bound.once_more(), self.shared.clone());
        async move {
            let served = match bound {
                Ok(Bound::Port(bound)) => match TcpListener::from_std(bound) {
                    Ok(listener) => serves(listener, shared).await,
                    Err(error) => Err(error),
                },
                Ok(Bound::Socket(socket)) => match Moving::with(socket) {
                    Ok(listener) => serves(listener, shared).await,
                    Err(error) => Err(error),
                },
                Err(error) => Err(error),
            };
            if let Err(error) = served {
                tracing::warn!(%error, "the hook endpoint stopped");
            }
        }
    }
}

fn routes(shared: Shared) -> Router {
    Router::new()
        .route("/notify/{event}", post(notify))
        .route("/ask/{event}", post(asking::ask))
        .route("/status/", post(status))
        .route("/status", post(status))
        .route("/call/{tool}", post(call))
        .route("/alive", get(alive))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(from_fn_with_state(shared.clone(), only_with_the_key))
        .with_state(shared)
}

async fn only_with_the_key(
    State(shared): State<Shared>,
    ConnectInfo(shown): ConnectInfo<Shown>,
    request: Request,
    next: Next,
) -> Response {
    if !has_the_key(&shared, request.headers()) {
        body::let_it_finish(request.into_body()).await;
        return (StatusCode::UNAUTHORIZED, [(header::CONNECTION, "close")]).into_response();
    }
    shown.has_the_key();
    next.run(request).await
}

fn has_the_key(shared: &Shared, headers: &HeaderMap) -> bool {
    let given = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    given.is_some_and(|given| same(given.as_bytes(), shared.key.now().as_bytes()))
}

fn session_in(headers: &HeaderMap) -> Option<SessionId> {
    let given = headers.get(SESSION_HEADER)?;
    given.to_str().ok()?.trim().parse().ok()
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
    let Some(session) = session_in(&headers) else {
        return StatusCode::NO_CONTENT;
    };
    match event(&name, &body) {
        Ok(event) if shared.has_noted(session, &event).await => StatusCode::NO_CONTENT,
        Ok(mut event) => {
            event.common.phone = phone_in(&headers);
            shared.hears(session, event).await;
            StatusCode::NO_CONTENT
        }
        Err(status) => status,
    }
}

async fn alive(State(shared): State<Shared>, headers: HeaderMap) -> StatusCode {
    match answers(&shared.incoming, session_in(&headers)).await {
        true => StatusCode::NO_CONTENT,
        false => StatusCode::SERVICE_UNAVAILABLE,
    }
}

pub(crate) async fn is_there(engine: mpsc::UnboundedSender<Incoming>) -> bool {
    answers(&engine, None).await
}

async fn answers(engine: &mpsc::UnboundedSender<Incoming>, session: Option<SessionId>) -> bool {
    let (answer, heard) = oneshot::channel();
    let _ = engine.send(Incoming::AreYouThere { session, answer });
    let told = tokio::time::timeout(LONGEST_SILENCE_OF_THE_ENGINE, heard).await;
    matches!(told, Ok(Ok(())))
}

async fn status(State(shared): State<Shared>, headers: HeaderMap, body: Bytes) -> Response {
    let Some(session) = session_in(&headers) else {
        return StatusCode::NO_CONTENT.into_response();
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
    let Some(session) = session_in(&headers) else {
        return StatusCode::NO_CONTENT.into_response();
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
    let tool_use = headers
        .get(TOOL_USE_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(as_tool_use)
        .map(str::to_owned);
    let asked = Asked {
        session,
        tool,
        arguments,
        tool_use,
    };
    let answer = tools.call(asked).await;
    (
        [(header::CONTENT_TYPE, "application/json")],
        answer.to_string(),
    )
        .into_response()
}
