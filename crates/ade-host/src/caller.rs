use std::collections::BTreeSet;
use std::os::fd::AsRawFd;

use tokio::net::UnixStream;

use crate::processes::{descends_from, session_of};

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
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Caller {
    process: u32,
    token: Option<Token>,
}

pub(crate) type Token = [u32; 8];

pub(crate) fn is_the_same_user(stream: &UnixStream) -> bool {
    let own = unsafe { libc::geteuid() };
    stream.peer_cred().is_ok_and(|peer| peer.uid() == own)
}

impl Caller {
    pub(crate) fn of(stream: &UnixStream) -> Result<Self, Stranger> {
        if !is_the_same_user(stream) {
            return Err(Stranger::AnotherUser);
        }
        let process = stream.peer_cred().ok().and_then(|peer| peer.pid());
        let process = process.and_then(|process| u32::try_from(process).ok());
        Ok(Self {
            process: process.ok_or(Stranger::Gone)?,
            token: token_of(stream),
        })
    }

    pub(crate) fn may_speak(&self, terminals: &BTreeSet<u32>) -> Result<(), Stranger> {
        let session = session_of(self.process).ok_or(Stranger::Gone)?;
        let own = std::process::id();
        if terminals.contains(&session) || (self.process != own && descends_from(self.process, own))
        {
            return Err(Stranger::OfAnAgent);
        }
        if crate::signature::is_wrong(self.token) {
            return Err(Stranger::Unsigned);
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn token_of(stream: &impl AsRawFd) -> Option<Token> {
    let mut token = Token::default();
    let mut length = libc::socklen_t::try_from(size_of::<Token>()).ok()?;
    let read = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERTOKEN,
            token.as_mut_ptr().cast(),
            &raw mut length,
        )
    };
    (read == 0).then_some(token)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn token_of(_: &impl AsRawFd) -> Option<Token> {
    None
}
