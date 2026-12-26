use std::collections::BTreeSet;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{QueueAsk, QueueDo, WindowId};
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::time::{Instant, sleep, timeout};

use crate::frame::Frame;
use crate::greeting::{greets, is_the_host_behind};
use crate::lock::{holder, is_held, raiser};
use crate::place::Place;
use crate::processes::{
    children_of, groups_in, is_anybody_in, is_named_as_a_host, number, raiser_of,
};
use crate::seats::{Seat, Seats};
use crate::serve::BUILD;
use crate::wire::{Hello, PROTOCOL, ToHost, ToWindow, When, WireError};

const GOES_BY_ITSELF: Duration = Duration::from_secs(3);
const DIES: Duration = Duration::from_secs(2);
const ANSWERS: Duration = Duration::from_secs(8);
const WRITES_ITS_LAST: Duration = Duration::from_secs(10);
const LOOKS_EVERY: Duration = Duration::from_millis(20);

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

pub(crate) async fn end(sessions: &BTreeSet<u32>) {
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
    let all = seats.live();
    all.iter().for_each(|seat| seat.lets_go());
    seats.forgets_the_gone();
    end(&seats.sessions()).await;
    all.len()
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
    stops(place, false).await
}

pub async fn stop_for_the_person(place: &Place) -> Result<Stopped, StopError> {
    stops(place, true).await
}

async fn stops(place: &Place, by_the_person: bool) -> Result<Stopped, StopError> {
    let was_raising = !is_held(place)? && keeps_from_raising(place).await?;
    if !is_held(place)? {
        return Ok(match was_raising {
            true => Stopped::Agents(0),
            false => Stopped::NobodyWasThere,
        });
    }
    match timeout(ANSWERS, asks(place, by_the_person)).await {
        Ok(Ok(Some(count))) if is_free(place, DIES).await? => return Ok(Stopped::Agents(count)),
        Ok(Err(StopError::Wire(error))) => return Err(error.into()),
        _ => {}
    }
    let is_leaving = !place.socket.exists();
    if is_leaving && is_free(place, WRITES_ITS_LAST).await? {
        return Ok(Stopped::Agents(0));
    }
    forces(place).await
}

async fn keeps_from_raising(place: &Place) -> Result<bool, StopError> {
    let Some(raiser_there) = raiser(place)? else {
        return Ok(false);
    };
    if !is_named_as_a_host(raiser_there) {
        return Err(StopError::Stranger(raiser_there));
    }
    for signal in [libc::SIGTERM, libc::SIGKILL] {
        if let Some(process) = number(raiser_there) {
            unsafe { libc::kill(process, signal) };
        }
        let begun = Instant::now();
        while begun.elapsed() < GOES_BY_ITSELF {
            if raiser(place)?.is_none() {
                return Ok(true);
            }
            sleep(LOOKS_EVERY).await;
        }
    }
    Err(StopError::Stays)
}

async fn asks(place: &Place, by_the_person: bool) -> Result<Option<usize>, StopError> {
    let mut stream = UnixStream::connect(&place.socket).await?;
    if !is_the_host_behind(&stream, None).await {
        return Ok(None);
    }
    let hello = Hello {
        protocol: PROTOCOL,
        build: BUILD.to_owned(),
        window: WindowId::new(),
        number: String::new(),
    };
    if let Err(error) = greets(&mut stream, None, hello).await {
        tracing::warn!(%error, "the host does not hear that it should stop");
        return Ok(None);
    }
    if by_the_person {
        let waits = QueueAsk::new(QueueDo::WaitForThePerson);
        let waits = ToHost::Queue(waits).frame()?;
        stream.write_all(&waits.bytes()?).await?;
    }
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
    if !is_named_as_a_host(process) {
        return Err(StopError::Stranger(process));
    }
    let sessions = children_of(process);
    let raiser = raiser_of(process);
    for signal in [libc::SIGTERM, libc::SIGKILL] {
        for process in raiser.into_iter().chain([process]).filter_map(number) {
            unsafe { libc::kill(process, signal) };
        }
        if is_free(place, GOES_BY_ITSELF + DIES).await? {
            end(&sessions).await;
            return Ok(Stopped::ByForce);
        }
    }
    Err(StopError::Stays)
}
