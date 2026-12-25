use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_core::WindowId;
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::time::{Instant, sleep, timeout};

use crate::frame::Frame;
use crate::lock::{holder, is_held};
use crate::place::Place;
use crate::processes::{children_of, groups_in, is_anybody_in, number, program_of};
use crate::seats::{Seat, Seats};
use crate::serve::BUILD;
use crate::wire::{Hello, PROTOCOL, ToHost, ToWindow, When, WireError};

const GOES_BY_ITSELF: Duration = Duration::from_secs(3);
const DIES: Duration = Duration::from_secs(2);
const ANSWERS: Duration = Duration::from_secs(8);
const LOOKS_EVERY: Duration = Duration::from_millis(20);
const NAME: &str = "usta-host";

#[derive(Debug, thiserror::Error)]
pub enum StopError {
    #[error("the host cannot be reached: {0}")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Wire(#[from] WireError),
    #[error("process {0} holds the lock and is not the host of Usta")]
    Stranger(u32),
    #[error("the host does not end")]
    Stays,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    NobodyWasThere,
    Agents(usize),
    ByForce,
}

fn signals(sessions: &BTreeSet<u32>, signal: libc::c_int) {
    for group in groups_in(sessions) {
        unsafe { libc::killpg(group, signal) };
    }
}

async fn end(sessions: &BTreeSet<u32>) {
    for signal in [libc::SIGHUP, libc::SIGCONT] {
        signals(sessions, signal);
    }
    if !are_gone(sessions, GOES_BY_ITSELF).await {
        signals(sessions, libc::SIGKILL);
        are_gone(sessions, DIES).await;
    }
}

pub(crate) async fn end_one(seat: Arc<Seat>) {
    end(&BTreeSet::from([seat.process()])).await;
}

pub(crate) async fn end_all(seats: &Seats) -> usize {
    let all = seats.live().len();
    end(&seats.sessions()).await;
    all
}

async fn are_gone(sessions: &BTreeSet<u32>, within: Duration) -> bool {
    let until = Instant::now() + within;
    while is_anybody_in(sessions) {
        if Instant::now() >= until {
            return false;
        }
        sleep(LOOKS_EVERY).await;
    }
    true
}

pub async fn stop(place: &Place) -> Result<Stopped, StopError> {
    if !is_held(place)? {
        return Ok(Stopped::NobodyWasThere);
    }
    match timeout(ANSWERS, asks(place)).await {
        Ok(Ok(Some(count))) if is_free(place, DIES).await? => return Ok(Stopped::Agents(count)),
        Ok(Err(StopError::Wire(error))) => return Err(error.into()),
        _ => {}
    }
    forces(place).await
}

async fn asks(place: &Place) -> Result<Option<usize>, StopError> {
    let mut stream = UnixStream::connect(&place.socket).await?;
    let hello = Hello {
        protocol: PROTOCOL,
        build: BUILD.to_owned(),
        window: WindowId::new(),
    };
    for said in [ToHost::Hello(hello), ToHost::Stop(When::Now)] {
        stream.write_all(&said.frame()?.bytes()?).await?;
    }
    while let Some(frame) = Frame::read(&mut stream).await? {
        if let Some(ToWindow::Leaving(_, count)) = ToWindow::read(&frame)? {
            return Ok(Some(count));
        }
    }
    Ok(None)
}

async fn is_free(place: &Place, within: Duration) -> io::Result<bool> {
    let until = Instant::now() + within;
    while is_held(place)? {
        if Instant::now() >= until {
            return Ok(false);
        }
        sleep(LOOKS_EVERY).await;
    }
    Ok(true)
}

async fn forces(place: &Place) -> Result<Stopped, StopError> {
    let Some(process) = holder(place)? else {
        return Ok(Stopped::ByForce);
    };
    if !is_a_host(process) {
        return Err(StopError::Stranger(process));
    }
    let sessions = children_of(process);
    for signal in [libc::SIGTERM, libc::SIGKILL] {
        if let Some(process) = number(process) {
            unsafe { libc::kill(process, signal) };
        }
        if is_free(place, GOES_BY_ITSELF + DIES).await? {
            end(&sessions).await;
            return Ok(Stopped::ByForce);
        }
    }
    Err(StopError::Stays)
}

fn is_a_host(process: u32) -> bool {
    program_of(process).is_some_and(|program| {
        let name = Path::new(&program).file_name();
        name.is_some_and(|name| name == NAME)
    })
}
