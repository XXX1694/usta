use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::Value;

use super::{Shared, session_in};
use crate::tools::{Asked, TOOL_USE_HEADER, as_tool_use};

pub(super) async fn call(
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
