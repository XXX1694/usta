use std::future::poll_fn;
use std::pin::Pin;
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody as _};

use super::BODY_LIMIT;

const POLITE: usize = 64 * 1024;
const POLITE_FOR: Duration = Duration::from_millis(200);

async fn next(body: &mut Body) -> Option<Result<Bytes, axum::Error>> {
    let frame = poll_fn(|cx| Pin::new(&mut *body).poll_frame(cx)).await?;
    Some(frame.map(|frame| frame.into_data().unwrap_or_default()))
}

pub(super) async fn let_it_finish(mut body: Body) {
    let mut left = POLITE;
    let reading = async {
        while let Some(Ok(piece)) = next(&mut body).await {
            left = left.saturating_sub(piece.len());
            if left == 0 {
                return;
            }
        }
    };
    let _ = tokio::time::timeout(POLITE_FOR, reading).await;
}

pub(super) async fn whole(mut body: Body) -> Option<Bytes> {
    let mut read = Vec::new();
    let mut is_too_large = false;
    while let Some(piece) = next(&mut body).await {
        let piece = piece.ok()?;
        is_too_large |= read.len() + piece.len() > BODY_LIMIT;
        if is_too_large {
            read = Vec::new();
        } else {
            read.extend_from_slice(&piece);
        }
    }
    (!is_too_large).then(|| Bytes::from(read))
}
