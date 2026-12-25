use std::io;
use std::sync::Arc;

use axum::serve::Listener;
use tokio::net::unix::SocketAddr;
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;

use crate::doorstep::Socket;

pub(super) struct Moving {
    socket: Arc<Socket>,
    now: UnixListener,
    moves: watch::Receiver<u64>,
}

impl Moving {
    pub(super) fn with(socket: Arc<Socket>) -> io::Result<Self> {
        let moves = socket.moves();
        let now = UnixListener::from_std(socket.listener()?)?;
        Ok(Self { socket, now, moves })
    }

    fn follows(&mut self) {
        match self.socket.listener().and_then(UnixListener::from_std) {
            Ok(listener) => self.now = listener,
            Err(error) => tracing::error!(%error, "the bridge does not hear at its new socket"),
        }
    }
}

impl Listener for Moving {
    type Io = UnixStream;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (UnixStream, SocketAddr) {
        loop {
            tokio::select! {
                came = Listener::accept(&mut self.now) => return came,
                Ok(()) = self.moves.changed() => {}
            }
            self.follows();
        }
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.now.local_addr()
    }
}
