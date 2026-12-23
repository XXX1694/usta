use std::convert::Infallible;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::body::{Body, Bytes};
use futures_core::Stream;
use tokio::sync::mpsc;

use crate::forwarder::SILENCE_SECONDS;

pub(crate) const QUICK: Duration = Duration::from_secs(5);
pub(crate) const PAUSE: Duration = Duration::from_secs(SILENCE_SECONDS / 3);
const SIGN: &[u8] = b" ";

struct Pieces(mpsc::Receiver<Bytes>);

impl Stream for Pieces {
    type Item = Result<Bytes, Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.0.poll_recv(context).map(|piece| piece.map(Ok))
    }
}

#[derive(Clone)]
pub(crate) struct Breath(mpsc::Sender<Bytes>);

impl Breath {
    pub(crate) fn new() -> (Self, Body) {
        let (sender, receiver) = mpsc::channel(4);
        (Self(sender), Body::from_stream(Pieces(receiver)))
    }

    pub(crate) async fn sign(&self) {
        let _ = self.0.send(Bytes::from_static(SIGN)).await;
    }

    pub(crate) async fn say(self, text: String) {
        let _ = self.0.send(Bytes::from(text)).await;
    }

    pub(crate) async fn nobody_listens(&self) {
        self.0.closed().await;
    }
}
