use std::collections::BTreeSet;
use std::io::{self, Read as _};
use std::path::Path;
use std::time::Duration;

use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use crate::caller::{Peer, Stranger};
use crate::frame::Frame;
use crate::start::StartError;
use crate::wire::{Challenge, Hello, ToHost, ToWindow, Welcome};

const SAYS_HELLO_WITHIN: Duration = Duration::from_secs(5);
const ANSWERS_WITHIN: Duration = Duration::from_secs(8);
const LONGEST_HELLO: usize = 64 * 1024;
const LONGEST_NUMBER: usize = 32;

fn new_number() -> io::Result<String> {
    let mut bytes = [0_u8; LONGEST_NUMBER];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn forgets_what_came_too_early(stream: &UnixStream) {
    let mut early = [0; 4 * 1024];
    let mut left = LONGEST_HELLO;
    while let Ok(read) = stream.try_read(&mut early) {
        left = left.saturating_sub(read);
        if read == 0 || left == 0 {
            return;
        }
    }
}

async fn tells(stream: &mut UnixStream, number: &str) -> Option<()> {
    let challenge = Challenge {
        number: number.to_owned(),
    };
    let frame = ToWindow::Challenge(challenge).frame().ok()?;
    stream.write_all(&frame.bytes().ok()?).await.ok()
}

async fn greeting(stream: &mut UnixStream) -> Option<Hello> {
    let first = Frame::read_up_to(stream, LONGEST_HELLO);
    let first = timeout(SAYS_HELLO_WITHIN, first).await.ok()?.ok()??;
    match ToHost::read(&first) {
        Ok(Some(ToHost::Hello(hello))) => Some(hello),
        _ => None,
    }
}

pub(crate) async fn is_met(
    stream: &mut UnixStream,
    terminals: BTreeSet<u32>,
) -> Result<Hello, Stranger> {
    let knocked = Peer::of(stream).ok_or(Stranger::Gone)?;
    let looked = spawn_blocking(move || knocked.may_speak(&terminals)).await;
    looked.unwrap_or(Err(Stranger::Gone))?;
    let number = new_number().map_err(|error| {
        tracing::error!(%error, "there is no number for a window");
        Stranger::Silent
    })?;
    forgets_what_came_too_early(stream);
    tells(stream, &number).await.ok_or(Stranger::Gone)?;
    let hello = greeting(stream).await.ok_or(Stranger::Silent)?;
    if hello.number != number {
        return Err(Stranger::Silent);
    }
    match Peer::of(stream) {
        Some(peer) if peer == knocked => Ok(hello),
        _ => Err(Stranger::Changed),
    }
}

pub(crate) async fn is_the_host_behind(stream: &UnixStream, program: Option<&Path>) -> bool {
    let program = program.map(Path::to_owned);
    let Some(peer) = Peer::of(stream) else {
        return false;
    };
    let looked = spawn_blocking(move || peer.is_the_host(program.as_deref()));
    looked.await.unwrap_or(false)
}

pub(crate) async fn greets(
    stream: &mut UnixStream,
    program: Option<&Path>,
    hello: Hello,
) -> Result<Welcome, StartError> {
    let number = match heard(stream).await? {
        ToWindow::Challenge(challenge) => challenge.number,
        ToWindow::Refused(refusal) => return Err(StartError::Refused(refusal.why)),
        _ => return Err(StartError::Stranger),
    };
    let hello = ToHost::Hello(Hello { number, ..hello });
    let hello = hello.frame().map_err(io::Error::other)?;
    stream.write_all(&hello.bytes()?).await?;
    let welcome = match heard(stream).await? {
        ToWindow::Welcome(welcome) => welcome,
        ToWindow::Refused(refusal) => return Err(StartError::Refused(refusal.why)),
        _ => return Err(StartError::Stranger),
    };
    match is_the_host_behind(stream, program).await {
        true => Ok(welcome),
        false => Err(StartError::Stranger),
    }
}

async fn heard(stream: &mut UnixStream) -> Result<ToWindow, StartError> {
    let frame = timeout(ANSWERS_WITHIN, Frame::read(stream)).await;
    let frame = frame.map_err(|_| StartError::Silent)??;
    let frame = frame.ok_or(StartError::Ended)?;
    let said = ToWindow::read(&frame).map_err(io::Error::other)?;
    said.ok_or(StartError::Stranger)
}
