use std::sync::Arc;
use std::time::Duration;

use ade_core::WindowId;
use tokio::io::{AsyncRead, AsyncWrite, BufReader};
use tokio::process::Child;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use super::Host;
use super::comes::{leaves, refusal, says};
use crate::frame::Frame;
use crate::lamp::{Lamp, Roll};
use crate::outbox::Outbox;
use crate::wire::{Refusal, ToHost, ToWindow};

const LONGEST_ANSWER: usize = 64 * 1024;
const GOES_OUT_WITHIN: Duration = Duration::from_secs(2);
const MOST_FALLS: u32 = 3;
const ONLY_ANSWERS: &str = "the lamp only answers a card";

pub(super) struct Lit {
    keeps: JoinHandle<()>,
}

impl Drop for Lit {
    fn drop(&mut self) {
        self.keeps.abort();
    }
}

struct Looks {
    wanted: watch::Receiver<bool>,
    windows: watch::Receiver<usize>,
    rolls: watch::Receiver<Roll>,
}

async fn turns<T>(watched: &mut watch::Receiver<T>) {
    if watched.changed().await.is_err() {
        std::future::pending::<()>().await;
    }
}

impl Looks {
    fn is_needed(&mut self) -> bool {
        let is_wanted = *self.wanted.borrow_and_update();
        let is_alone = *self.windows.borrow_and_update() == 0;
        let says_something = self.rolls.borrow_and_update().says_something();
        is_wanted && is_alone && says_something
    }

    async fn changes(&mut self) {
        tokio::select! {
            () = turns(&mut self.wanted) => {}
            () = turns(&mut self.windows) => {}
            () = turns(&mut self.rolls) => {}
        }
    }

    async fn is_needed_as(&mut self, needed: bool) {
        while self.is_needed() != needed {
            self.changes().await;
        }
    }
}

pub(super) fn keeps(
    host: Arc<Host>,
    lamp: Lamp,
    rolls: watch::Receiver<Roll>,
    wanted: watch::Receiver<bool>,
) -> Lit {
    let looks = Looks {
        wanted,
        windows: host.windows.subscribe(),
        rolls,
    };
    Lit {
        keeps: tokio::spawn(lights_when_needed(host, lamp, looks)),
    }
}

async fn rests_after(falls: u32, lamp: &Lamp, looks: &mut Looks) -> u32 {
    let need_ends = looks.is_needed_as(false);
    let has_ended = match falls >= MOST_FALLS {
        true => {
            need_ends.await;
            true
        }
        false => timeout(lamp.again_after * falls, need_ends).await.is_ok(),
    };
    match has_ended {
        true => 0,
        false => falls,
    }
}

async fn lights_when_needed(host: Arc<Host>, lamp: Lamp, mut looks: Looks) {
    let mut falls = 0;
    loop {
        looks.is_needed_as(true).await;
        let mut child = match lamp.lights() {
            Ok(child) => child,
            Err(error) => {
                tracing::warn!(%error, "the sign in the menu bar does not start");
                falls = rests_after(MOST_FALLS, &lamp, &mut looks).await;
                continue;
            }
        };
        let went_out_alone = match child.stdout.take().zip(child.stdin.take()) {
            Some((reads, writes)) => tokio::select! {
                () = serves(&host, reads, writes, looks.rolls.clone()) => true,
                () = looks.is_needed_as(false) => false,
            },
            None => true,
        };
        goes_out(child).await;
        falls = match went_out_alone {
            true => {
                tracing::warn!(tries = falls, "the sign in the menu bar went out by itself");
                rests_after(falls + 1, &lamp, &mut looks).await
            }
            false => 0,
        };
    }
}

async fn goes_out(mut child: Child) {
    if timeout(GOES_OUT_WITHIN, child.wait()).await.is_err() {
        let _ = child.kill().await;
    }
}

fn not_taken(number: u64, why: &str) -> ToWindow {
    ToWindow::Refused(Refusal {
        terminal: None,
        event: Some(number),
        why: why.to_owned(),
    })
}

async fn hears(host: &Host, lamp: WindowId, reads: impl AsyncRead + Unpin, outbox: &Outbox) {
    let mut reads = BufReader::new(reads);
    while let Ok(Some(frame)) = Frame::read_up_to(&mut reads, LONGEST_ANSWER).await {
        match ToHost::read(&frame) {
            Ok(Some(ToHost::Publish(number, written))) => {
                let taken = host.known.answers(lamp, number, &written, &host.clerk);
                outbox.say(match taken {
                    Ok(heard) => ToWindow::Heard(heard),
                    Err(why) => not_taken(number, why),
                });
            }
            Ok(_) => outbox.say(refusal(ONLY_ANSWERS)),
            Err(error) => outbox.say(refusal(error)),
        }
    }
}

async fn tells(mut rolls: watch::Receiver<Roll>, outbox: &Outbox) {
    rolls.mark_changed();
    while rolls.changed().await.is_ok() {
        let roll = rolls.borrow_and_update().clone();
        outbox.say(ToWindow::Roll(roll));
    }
    std::future::pending::<()>().await;
}

struct Served<'a> {
    host: &'a Host,
    lamp: WindowId,
    outbox: Arc<Outbox>,
}

impl<'a> Served<'a> {
    fn by(host: &'a Host) -> Self {
        let (outbox, lamp) = (Arc::<Outbox>::default(), WindowId::new());
        let ledger = host.clerk.ledger();
        host.known
            .welcomes(lamp, &outbox, ledger, |heard, refused, ledger| {
                host.welcome(heard, refused, ledger)
            });
        Self { host, lamp, outbox }
    }
}

impl Drop for Served<'_> {
    fn drop(&mut self) {
        self.host.known.forgets(self.lamp);
    }
}

pub(super) async fn serves(
    host: &Host,
    reads: impl AsyncRead + Unpin,
    writes: impl AsyncWrite + Unpin,
    rolls: watch::Receiver<Roll>,
) {
    let served = Served::by(host);
    let (lamp, outbox) = (served.lamp, &served.outbox);
    tokio::select! {
        () = hears(host, lamp, reads, outbox) => {}
        _ = says(host, writes, outbox) => {}
        () = tells(rolls, outbox) => {}
        () = leaves(host, outbox) => {}
        () = outbox.lets_go() => {}
    }
}

#[cfg(test)]
mod tests;
