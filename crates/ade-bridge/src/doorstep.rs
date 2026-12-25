use std::fs;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};

use ade_core::disk;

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

    pub(crate) fn is_left(&self) {
        if let Doorstep::Socket(socket) = self {
            let _ = fs::remove_file(socket);
        }
    }
}

#[derive(Debug)]
pub(crate) enum Bound {
    Port(TcpListener),
    Socket(UnixListener, PathBuf),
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
        if let Some(folder) = socket.parent() {
            disk::create_own_folder(folder)?;
            disk::close_folder(folder)?;
        }
        match fs::remove_file(socket) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let bound = UnixListener::bind(socket)?;
        disk::close_socket(socket)?;
        bound.set_nonblocking(true)?;
        Ok(Bound::Socket(bound, socket.to_owned()))
    }

    pub(crate) fn doorstep(&self) -> io::Result<Doorstep> {
        match self {
            Bound::Port(bound) => Ok(Doorstep::Port(bound.local_addr()?.port())),
            Bound::Socket(_, socket) => Ok(Doorstep::Socket(socket.clone())),
        }
    }

    pub(crate) fn once_more(&self) -> io::Result<Self> {
        match self {
            Bound::Port(bound) => bound.try_clone().map(Bound::Port),
            Bound::Socket(bound, socket) => Ok(Bound::Socket(bound.try_clone()?, socket.clone())),
        }
    }
}
