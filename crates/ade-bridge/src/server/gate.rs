use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::Sleep;

pub(super) const MOST_CONNECTIONS: usize = 128;
const KEY_IS_DUE: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, Default)]
pub(super) struct Shown(Arc<AtomicBool>);

impl Shown {
    pub(super) fn has_the_key(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn is_known(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

impl Connected<IncomingStream<'_, Gate>> for Shown {
    fn connect_info(stream: IncomingStream<'_, Gate>) -> Self {
        stream.remote_addr().clone()
    }
}

pub(super) struct Gate {
    listener: TcpListener,
    seats: Arc<Semaphore>,
}

impl Gate {
    pub(super) fn before(listener: TcpListener) -> Self {
        Self {
            listener,
            seats: Arc::new(Semaphore::new(MOST_CONNECTIONS)),
        }
    }
}

impl Listener for Gate {
    type Io = Seat;
    type Addr = Shown;

    async fn accept(&mut self) -> (Seat, Shown) {
        let taken = Arc::clone(&self.seats).acquire_owned().await.ok();
        let (stream, _) = Listener::accept(&mut self.listener).await;
        let shown = Shown::default();
        let seat = Seat {
            stream,
            shown: shown.clone(),
            due: Box::pin(tokio::time::sleep(KEY_IS_DUE)),
            _taken: taken,
        };
        (seat, shown)
    }

    fn local_addr(&self) -> io::Result<Shown> {
        Ok(Shown::default())
    }
}

pub(super) struct Seat {
    stream: TcpStream,
    shown: Shown,
    due: Pin<Box<Sleep>>,
    _taken: Option<OwnedSemaphorePermit>,
}

impl AsyncRead for Seat {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        into: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if !self.shown.is_known() && self.due.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
        }
        Pin::new(&mut self.stream).poll_read(cx, into)
    }
}

impl AsyncWrite for Seat {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(cx, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}
