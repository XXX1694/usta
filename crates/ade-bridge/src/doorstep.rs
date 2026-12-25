use std::fs;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::disk::{self, Mark};
use tokio::sync::watch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Doorstep {
    Port(u16),
    Socket(PathBuf),
}

impl From<u16> for Doorstep {
    fn from(port: u16) -> Self {
        Doorstep::Port(port)
    }
}

impl Doorstep {
    pub(crate) fn line(&self) -> String {
        match self {
            Doorstep::Port(port) => port.to_string(),
            Doorstep::Socket(socket) => socket.to_string_lossy().into_owned(),
        }
    }

    pub(crate) fn announced(endpoint: &str) -> Option<Self> {
        let line = endpoint.lines().next()?;
        if line.starts_with('/') {
            return Some(Doorstep::Socket(PathBuf::from(line)));
        }
        line.trim().parse().ok().map(Doorstep::Port)
    }
}

struct Standing {
    listener: UnixListener,
    mark: Option<Mark>,
}

pub(crate) struct Socket {
    path: PathBuf,
    standing: Mutex<Standing>,
    moves: watch::Sender<u64>,
}

fn stands_at(path: &Path) -> io::Result<Standing> {
    if let Some(folder) = path.parent() {
        disk::own_folder(folder)?;
    }
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let listener = UnixListener::bind(path)?;
    disk::close_socket(path)?;
    listener.set_nonblocking(true)?;
    let mark = disk::mark_of(path);
    Ok(Standing { listener, mark })
}

impl Socket {
    fn standing(&self) -> MutexGuard<'_, Standing> {
        self.standing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn is_in_its_place(&self) -> bool {
        let mark = disk::mark_of(&self.path);
        mark.is_some() && mark == self.standing().mark
    }

    pub(crate) fn stands_again(&self) -> io::Result<()> {
        *self.standing() = stands_at(&self.path)?;
        self.moves.send_modify(|moves| *moves += 1);
        Ok(())
    }

    pub(crate) fn is_left(&self) {
        if self.is_in_its_place() {
            let _ = fs::remove_file(&self.path);
        }
    }

    pub(crate) fn listener(&self) -> io::Result<UnixListener> {
        self.standing().listener.try_clone()
    }

    pub(crate) fn moves(&self) -> watch::Receiver<u64> {
        self.moves.subscribe()
    }
}

pub(crate) enum Bound {
    Port(TcpListener),
    Socket(Arc<Socket>),
}

fn can_be_told(socket: &Path) -> bool {
    socket.is_absolute() && socket.to_str().is_some_and(|path| !path.contains('\n'))
}

impl Bound {
    pub(crate) fn to_a_port() -> io::Result<Self> {
        let bound = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
        Self::over(bound)
    }

    pub(crate) fn over(bound: TcpListener) -> io::Result<Self> {
        bound.set_nonblocking(true)?;
        Ok(Bound::Port(bound))
    }

    pub(crate) fn to_a_socket(socket: &Path) -> io::Result<Self> {
        if !can_be_told(socket) {
            let told = format!("{} cannot be told to a hook", socket.display());
            return Err(io::Error::new(io::ErrorKind::InvalidInput, told));
        }
        Ok(Bound::Socket(Arc::new(Socket {
            standing: Mutex::new(stands_at(socket)?),
            path: socket.to_owned(),
            moves: watch::Sender::new(0),
        })))
    }

    pub(crate) fn doorstep(&self) -> io::Result<Doorstep> {
        match self {
            Bound::Port(bound) => Ok(Doorstep::Port(bound.local_addr()?.port())),
            Bound::Socket(socket) => Ok(Doorstep::Socket(socket.path.clone())),
        }
    }

    pub(crate) fn once_more(&self) -> io::Result<Self> {
        match self {
            Bound::Port(bound) => bound.try_clone().map(Bound::Port),
            Bound::Socket(socket) => Ok(Bound::Socket(Arc::clone(socket))),
        }
    }

    pub(crate) fn socket(&self) -> Option<Arc<Socket>> {
        match self {
            Bound::Port(_) => None,
            Bound::Socket(socket) => Some(Arc::clone(socket)),
        }
    }
}
