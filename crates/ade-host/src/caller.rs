use std::collections::BTreeSet;
use std::os::fd::AsRawFd;
use std::path::Path;

use crate::processes::{comes_from, is_named_as_a_host, is_run_from};
use crate::signature;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Stranger {
    #[error("somebody else on this Mac")]
    AnotherUser,
    #[error("a program that is already gone")]
    Gone,
    #[error("a program that an agent runs")]
    OfAnAgent,
    #[error("a program that Usta did not sign")]
    Unsigned,
    #[error("another program than the one that knocked")]
    Changed,
    #[error("who does not say hello first")]
    Silent,
}

pub(crate) type Token = [u32; 8];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Peer {
    process: u32,
    user: u32,
    token: Option<Token>,
}

impl Peer {
    pub(crate) fn of(stream: &impl AsRawFd) -> Option<Self> {
        let socket = stream.as_raw_fd();
        Some(Self {
            process: asked::process_of(socket)?,
            user: asked::user_of(socket)?,
            token: asked::token_of(socket),
        })
    }

    #[cfg(test)]
    pub(crate) fn token(self) -> Option<Token> {
        self.token
    }

    fn is_this_program(self) -> bool {
        self.process == std::process::id()
    }

    fn is_the_same_user(self) -> bool {
        self.user == unsafe { libc::geteuid() }
    }

    pub(crate) fn may_speak(self, terminals: &BTreeSet<u32>) -> Result<(), Stranger> {
        if !self.is_the_same_user() {
            return Err(Stranger::AnotherUser);
        }
        let host = std::process::id();
        if !self.is_this_program() && comes_from(self.process, host, terminals)? {
            return Err(Stranger::OfAnAgent);
        }
        if signature::is_wrong(self.token) {
            return Err(Stranger::Unsigned);
        }
        Ok(())
    }

    pub(crate) fn is_the_host(self, program: Option<&Path>) -> bool {
        let is_known = match program {
            _ if self.is_this_program() => true,
            Some(program) => is_run_from(self.process, program),
            None => is_named_as_a_host(self.process),
        };
        self.is_the_same_user() && is_known && !signature::is_wrong(self.token)
    }
}

#[cfg(target_os = "macos")]
mod asked {
    use std::os::fd::RawFd;

    use super::Token;

    fn read<T: Default>(socket: RawFd, name: libc::c_int) -> Option<T> {
        let mut told = T::default();
        let mut length = libc::socklen_t::try_from(size_of::<T>()).ok()?;
        let into = (&raw mut told).cast();
        let read =
            unsafe { libc::getsockopt(socket, libc::SOL_LOCAL, name, into, &raw mut length) };
        (read == 0).then_some(told)
    }

    pub(super) fn process_of(socket: RawFd) -> Option<u32> {
        let process = read::<libc::pid_t>(socket, libc::LOCAL_PEERPID)?;
        u32::try_from(process).ok().filter(|process| *process > 0)
    }

    pub(super) fn user_of(socket: RawFd) -> Option<u32> {
        let (mut user, mut group) = (0, 0);
        let read = unsafe { libc::getpeereid(socket, &raw mut user, &raw mut group) };
        (read == 0).then_some(user)
    }

    pub(super) fn token_of(socket: RawFd) -> Option<Token> {
        read(socket, libc::LOCAL_PEERTOKEN)
    }
}

#[cfg(not(target_os = "macos"))]
mod asked {
    use std::os::fd::RawFd;

    use super::Token;

    fn peer(socket: RawFd) -> Option<libc::ucred> {
        let mut told = libc::ucred {
            pid: 0,
            uid: 0,
            gid: 0,
        };
        let mut length = libc::socklen_t::try_from(size_of::<libc::ucred>()).ok()?;
        let into = (&raw mut told).cast();
        let name = libc::SO_PEERCRED;
        let read =
            unsafe { libc::getsockopt(socket, libc::SOL_SOCKET, name, into, &raw mut length) };
        (read == 0).then_some(told)
    }

    pub(super) fn process_of(socket: RawFd) -> Option<u32> {
        u32::try_from(peer(socket)?.pid).ok()
    }

    pub(super) fn user_of(socket: RawFd) -> Option<u32> {
        peer(socket).map(|peer| peer.uid)
    }

    pub(super) fn token_of(_: RawFd) -> Option<Token> {
        None
    }
}
