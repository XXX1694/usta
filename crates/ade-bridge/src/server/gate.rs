use std::collections::VecDeque;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::time::Sleep;

const MOST_STRANGERS: usize = 128;
const KEY_IS_DUE: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, Default)]
struct Strangers(Arc<Mutex<VecDeque<(u64, oneshot::Sender<()>)>>>);

impl Strangers {
    fn all(&self) -> MutexGuard<'_, VecDeque<(u64, oneshot::Sender<()>)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn comes_in(&self, number: u64) -> oneshot::Receiver<()> {
        let (stays, is_put_out) = oneshot::channel();
        let mut all = self.all();
        all.push_back((number, stays));
        if all.len() > MOST_STRANGERS {
            all.pop_front();
        }
        is_put_out
    }

    fn is_none_any_more(&self, number: u64) {
        self.all().retain(|(known, _)| *known != number);
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Shown {
    number: u64,
    is_known: Arc<AtomicBool>,
    strangers: Strangers,
}

impl Shown {
    pub(super) fn has_the_key(&self) {
        self.is_known.store(true, Ordering::SeqCst);
        self.strangers.is_none_any_more(self.number);
    }

    fn is_known(&self) -> bool {
        self.is_known.load(Ordering::SeqCst)
    }
}

impl Connected<IncomingStream<'_, Gate>> for Shown {
    fn connect_info(stream: IncomingStream<'_, Gate>) -> Self {
        stream.remote_addr().clone()
    }
}

pub(super) struct Gate {
    listener: TcpListener,
    strangers: Strangers,
    next: u64,
}

impl Gate {
    pub(super) fn before(listener: TcpListener) -> Self {
        Self {
            listener,
            strangers: Strangers::default(),
            next: 0,
        }
    }
}

impl Listener for Gate {
    type Io = Seat;
    type Addr = Shown;

    async fn accept(&mut self) -> (Seat, Shown) {
        let (stream, _) = Listener::accept(&mut self.listener).await;
        self.next += 1;
        let shown = Shown {
            number: self.next,
            is_known: Arc::default(),
            strangers: self.strangers.clone(),
        };
        let seat = Seat {
            stream,
            is_put_out: self.strangers.comes_in(self.next),
            shown: shown.clone(),
            due: Box::pin(tokio::time::sleep(KEY_IS_DUE)),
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
    is_put_out: oneshot::Receiver<()>,
    due: Pin<Box<Sleep>>,
}

impl Seat {
    fn must_go(&mut self, cx: &mut Context<'_>) -> bool {
        !self.shown.is_known()
            && (Pin::new(&mut self.is_put_out).poll(cx).is_ready()
                || self.due.as_mut().poll(cx).is_ready())
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        self.shown.strangers.is_none_any_more(self.shown.number);
    }
}

impl AsyncRead for Seat {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        into: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.must_go(cx) {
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
