use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::time::{Instant, sleep, timeout};

use crate::frame::Frame;
use crate::lock::holder;
use crate::place::Place;
use crate::seats::{Seat, Seats};
use crate::wire::{ToHost, ToWindow, When, WireError};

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

fn signals(group: u32, signal: libc::c_int) {
    if let Ok(group) = libc::pid_t::try_from(group)
        && group > 1
    {
        unsafe { libc::killpg(group, signal) };
    }
}

pub(crate) async fn end_all(seats: &Seats) -> usize {
    let all = seats.live();
    for seat in &all {
        signals(seat.process(), libc::SIGHUP);
    }
    if !are_gone(seats, GOES_BY_ITSELF).await {
        for seat in seats.live() {
            signals(seat.process(), libc::SIGKILL);
        }
        are_gone(seats, DIES).await;
    }
    all.len()
}

pub(crate) async fn end_one(seat: Arc<Seat>) {
    signals(seat.process(), libc::SIGHUP);
    let until = Instant::now() + GOES_BY_ITSELF;
    while seat.is_live() {
        if Instant::now() >= until {
            signals(seat.process(), libc::SIGKILL);
            return;
        }
        sleep(LOOKS_EVERY).await;
    }
}

async fn are_gone(seats: &Seats, within: Duration) -> bool {
    let until = Instant::now() + within;
    while !seats.live().is_empty() {
        if Instant::now() >= until {
            return false;
        }
        sleep(LOOKS_EVERY).await;
    }
    true
}

pub async fn stop(place: &Place) -> Result<Stopped, StopError> {
    if holder(place)?.is_none() {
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
    let stop = ToHost::Stop(When::Now).frame()?;
    stream.write_all(&stop.bytes()?).await?;
    while let Some(frame) = Frame::read(&mut stream).await? {
        if let Some(ToWindow::Leaving(_, count)) = ToWindow::read(&frame)? {
            return Ok(Some(count));
        }
    }
    Ok(None)
}

async fn is_free(place: &Place, within: Duration) -> io::Result<bool> {
    let until = Instant::now() + within;
    while holder(place)?.is_some() {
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
    for signal in [libc::SIGTERM, libc::SIGKILL] {
        if let Ok(process) = libc::pid_t::try_from(process) {
            unsafe { libc::kill(process, signal) };
        }
        if is_free(place, GOES_BY_ITSELF + DIES).await? {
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

#[cfg(target_os = "macos")]
fn program_of(process: u32) -> Option<String> {
    const LONGEST: usize = 4 * 1024;
    let mut path = vec![0_u8; LONGEST];
    let room = u32::try_from(path.len()).ok()?;
    let process = libc::c_int::try_from(process).ok()?;
    let length = unsafe { libc::proc_pidpath(process, path.as_mut_ptr().cast(), room) };
    path.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
    String::from_utf8(path).ok()
}

#[cfg(not(target_os = "macos"))]
fn program_of(process: u32) -> Option<String> {
    let program = std::fs::read_link(format!("/proc/{process}/exe")).ok()?;
    program.into_os_string().into_string().ok()
}
