use std::collections::VecDeque;
use std::fmt;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpStream, UnixStream};
use tokio::sync::oneshot;
use tokio::time::{Instant, Sleep};

const MOST_STRANGERS: usize = 1_024;
const STAYS_AT_LEAST: Duration = Duration::from_millis(50);
const KEY_IS_DUE: Duration = Duration::from_millis(500);

struct Stranger {
    number: u64,
    since: Instant,
    _stays: oneshot::Sender<()>,
}

type Queue = VecDeque<Stranger>;

#[derive(Clone, Default)]
struct Strangers(Arc<Mutex<Queue>>);

impl Strangers {
    fn all(&self) -> MutexGuard<'_, Queue> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn comes_in(&self, number: u64) -> oneshot::Receiver<()> {
        let (stays, is_put_out) = oneshot::channel();
        self.all().push_back(Stranger {
            number,
            since: Instant::now(),
            _stays: stays,
        });
        is_put_out
    }

    fn puts_out_the_oldest(&self) -> Result<(), Duration> {
        let mut all = self.all();
        let Some(oldest) = all.front().filter(|_| all.len() >= MOST_STRANGERS) else {
            return Ok(());
        };
        let left = STAYS_AT_LEAST.saturating_sub(oldest.since.elapsed());
        if !left.is_zero() {
            return Err(left);
        }
        all.pop_front();
        Ok(())
    }

    fn is_none_any_more(&self, number: u64) {
        self.all().retain(|known| known.number != number);
    }
}

#[derive(Clone, Default)]
pub(super) struct Shown {
    number: u64,
    is_known: Arc<AtomicBool>,
    strangers: Strangers,
}

impl fmt::Debug for Shown {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Shown").field(&self.number).finish()
    }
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

impl<L: Listener<Io: Leaves>> Connected<IncomingStream<'_, Gate<L>>> for Shown {
    fn connect_info(stream: IncomingStream<'_, Gate<L>>) -> Self {
        stream.remote_addr().clone()
    }
}

pub(super) trait Leaves {
    fn leaves_nothing_behind(&self) {}
}

impl Leaves for TcpStream {
    fn leaves_nothing_behind(&self) {
        let _ = self.set_zero_linger();
    }
}

impl Leaves for UnixStream {}

pub(super) struct Gate<L> {
    listener: L,
    strangers: Strangers,
    next: u64,
}

impl<L> Gate<L> {
    pub(super) fn before(listener: L) -> Self {
        Self {
            listener,
            strangers: Strangers::default(),
            next: 0,
        }
    }
}

impl<L: Listener<Io: Leaves>> Listener for Gate<L> {
    type Io = Seat<L::Io>;
    type Addr = Shown;

    async fn accept(&mut self) -> (Seat<L::Io>, Shown) {
        while let Err(left) = self.strangers.puts_out_the_oldest() {
            tokio::time::sleep(left).await;
        }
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

pub(super) struct Seat<S> {
    stream: S,
    shown: Shown,
    is_put_out: oneshot::Receiver<()>,
    due: Pin<Box<Sleep>>,
}

impl<S: Leaves> Seat<S> {
    fn must_go(&mut self, cx: &mut Context<'_>) -> bool {
        let must_go = !self.shown.is_known()
            && (Pin::new(&mut self.is_put_out).poll(cx).is_ready()
                || self.due.as_mut().poll(cx).is_ready());
        if must_go {
            self.stream.leaves_nothing_behind();
        }
        must_go
    }
}

impl<S> Drop for Seat<S> {
    fn drop(&mut self) {
        self.shown.strangers.is_none_any_more(self.shown.number);
    }
}

impl<S: AsyncRead + Leaves + Unpin> AsyncRead for Seat<S> {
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

impl<S: AsyncWrite + Unpin> AsyncWrite for Seat<S> {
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
