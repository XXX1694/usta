use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use tokio::io::AsyncReadExt as _;
use tokio::process::{Child, Command};
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::time::{MissedTickBehavior, interval, sleep};

use crate::start::READY;

pub const RAISED: &str = "USTA_HOST_WAS_RAISED";
const LIVED_WELL: Duration = Duration::from_secs(600);
const LOOKS_EVERY: Duration = Duration::from_secs(60);
const PAUSES: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(5),
    Duration::from_secs(15),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watched {
    LeftInOrder,
    NeverStood,
    FellTooOften,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worker {
    Lives,
    Ended,
}

struct Told([Signal; 3]);

impl Told {
    fn listens() -> io::Result<Self> {
        Ok(Self([
            signal(SignalKind::terminate())?,
            signal(SignalKind::interrupt())?,
            signal(SignalKind::hangup())?,
        ]))
    }

    async fn is_told_to_stop(&mut self) {
        let [asked, ended, hung] = &mut self.0;
        tokio::select! {
            _ = asked.recv() => {}
            _ = ended.recv() => {}
            _ = hung.recv() => {}
        }
    }
}

fn begins(program: &Path, words: &[OsString], falls: usize) -> io::Result<Child> {
    let mut command = std::process::Command::new(program);
    command
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    if falls > 0 {
        command.env(RAISED, falls.to_string());
    }
    ade_core::takes_nothing_along(&mut command);
    Command::from(command).spawn()
}

async fn stands(child: &mut Child) -> bool {
    let Some(mut says) = child.stdout.take() else {
        return false;
    };
    let mut word = [0];
    says.read_exact(&mut word).await.is_ok() && word == [READY]
}

fn asks_to_leave(child: &Child) {
    let process = child.id().and_then(|process| i32::try_from(process).ok());
    if let Some(process) = process {
        unsafe { libc::kill(process, libc::SIGTERM) };
    }
}

pub async fn watches_over(
    program: &Path,
    words: &[OsString],
    is_ready: impl FnOnce(),
) -> io::Result<Watched> {
    watches_beside(program, words, is_ready, |_| {}).await
}

pub async fn stays_until(mut is_settled: impl FnMut() -> bool) -> io::Result<()> {
    let mut told = Told::listens()?;
    let mut looks = interval(LOOKS_EVERY);
    looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        tokio::select! {
            _ = looks.tick() => {
                if is_settled() {
                    return Ok(());
                }
            }
            () = told.is_told_to_stop() => return Ok(()),
        }
    }
}

pub async fn watches_beside(
    program: &Path,
    words: &[OsString],
    is_ready: impl FnOnce(),
    mut sees: impl FnMut(Worker),
) -> io::Result<Watched> {
    let mut told = Told::listens()?;
    let mut looks = interval(LOOKS_EVERY);
    looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut is_ready = Some(is_ready);
    let mut falls = 0;
    loop {
        let begun = Instant::now();
        let mut child = begins(program, words, falls)?;
        match (stands(&mut child).await, is_ready.take()) {
            (true, Some(is_ready)) => is_ready(),
            (false, Some(_)) => {
                child.wait().await?;
                sees(Worker::Ended);
                return Ok(Watched::NeverStood);
            }
            (_, None) => {}
        }
        let ended = loop {
            tokio::select! {
                ended = child.wait() => break ended,
                () = told.is_told_to_stop() => {
                    asks_to_leave(&child);
                    let left = child.wait().await;
                    sees(Worker::Ended);
                    return left.map(|_| Watched::LeftInOrder);
                }
                _ = looks.tick() => sees(Worker::Lives),
            }
        };
        sees(Worker::Ended);
        let ended = ended?;
        if ended.success() {
            return Ok(Watched::LeftInOrder);
        }
        if begun.elapsed() >= LIVED_WELL {
            falls = 0;
        }
        let Some(pause) = PAUSES.get(falls) else {
            return Ok(Watched::FellTooOften);
        };
        falls += 1;
        tokio::select! {
            () = sleep(*pause) => {}
            () = told.is_told_to_stop() => return Ok(Watched::LeftInOrder),
        }
    }
}
