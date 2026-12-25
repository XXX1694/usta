use std::fs;
use std::io;
use std::time::Duration;

use tokio::net::{UnixListener, UnixStream};
use tokio::time::sleep;

use crate::files::{Mark, mark_of};
use crate::lock::Lock;
use crate::place::Place;

const A_BREATH: Duration = Duration::from_secs(1);

pub(crate) struct Door {
    place: Place,
    lock: Option<Lock>,
    listener: UnixListener,
    mark: Option<Mark>,
}

fn opened(place: &Place) -> io::Result<(UnixListener, Option<Mark>)> {
    match fs::remove_file(&place.socket) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let listener = UnixListener::bind(&place.socket)?;
    ade_core::disk::close_socket(&place.socket)?;
    Ok((listener, mark_of(&place.socket)))
}

impl Door {
    pub(crate) fn opens(place: &Place, lock: Option<Lock>) -> io::Result<Self> {
        let (listener, mark) = opened(place)?;
        Ok(Self {
            place: place.clone(),
            lock,
            listener,
            mark,
        })
    }

    pub(crate) async fn comes(&mut self) -> UnixStream {
        loop {
            match self.listener.accept().await {
                Ok((stream, _)) => return stream,
                Err(error) => {
                    tracing::warn!(%error, "a window could not be let in");
                    sleep(A_BREATH).await;
                }
            }
        }
    }

    pub(crate) fn stands_again(&mut self) {
        match self
            .lock
            .as_mut()
            .map(|lock| lock.stands_again(&self.place))
        {
            Some(Ok(true)) => tracing::warn!("the lock of the host was gone and is back"),
            Some(Err(error)) => {
                tracing::error!(%error, "the host cannot get its lock back");
                return;
            }
            Some(Ok(false)) | None => {}
        }
        if mark_of(&self.place.socket) == self.mark {
            return;
        }
        match self.place.is_made().and_then(|()| opened(&self.place)) {
            Ok((listener, mark)) => {
                (self.listener, self.mark) = (listener, mark);
                tracing::warn!("the socket of the host was gone or another's and is back");
            }
            Err(error) => tracing::error!(%error, "the host cannot open its door again"),
        }
    }

    pub(crate) fn closes(self) -> Option<Lock> {
        if mark_of(&self.place.socket) == self.mark {
            let _ = fs::remove_file(&self.place.socket);
        }
        self.lock
    }
}
