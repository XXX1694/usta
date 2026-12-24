use std::future::poll_fn;
use std::pin::Pin;

use axum::body::{Body, Bytes, HttpBody as _};

use super::BODY_LIMIT;

pub(super) async fn whole(mut body: Body) -> Option<Bytes> {
    let mut read = Vec::new();
    let mut is_too_large = false;
    while let Some(frame) = poll_fn(|cx| Pin::new(&mut body).poll_frame(cx)).await {
        let Ok(piece) = frame.ok()?.into_data() else {
            continue;
        };
        is_too_large |= read.len() + piece.len() > BODY_LIMIT;
        if is_too_large {
            read = Vec::new();
        } else {
            read.extend_from_slice(&piece);
        }
    }
    (!is_too_large).then(|| Bytes::from(read))
}
