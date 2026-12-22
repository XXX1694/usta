use std::future::pending;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::watch;
use tokio::time::{sleep, timeout};

use super::asks::Ask;
use super::glass::Glass;
use super::hand::{Hand, Heard, Left};
use crate::android::controller::Controller;
use crate::android::door::Door;
use crate::android::grpc::{Channel, Fault};
use crate::error::DeviceError;
use crate::live::{Feed, Pace, Picture, State, Turn, Wish};

const OPENING: &str = "Opening the emulator's screen";
const JUST_BOOTED: &str = "Android has just started, its first seconds are slow";
const SILENT: &str = "The emulator stopped answering.";
const GONE: &str = "The emulator has closed.";
const SLOW_FOR: Duration = Duration::from_secs(20);
const QUIET: Duration = Duration::from_secs(5);
const LAST_LIFTS: Duration = Duration::from_secs(2);
const FIRST_WAIT: Duration = Duration::from_millis(300);
const LONGEST_WAIT: Duration = Duration::from_secs(3);

pub(super) struct Source {
    pub(super) door: Door,
    pub(super) feed: Feed,
    pub(super) asks: UnboundedReceiver<Ask>,
    pub(super) panel: Option<(i32, i32)>,
    pub(super) held: Turn,
    pub(super) left: Left,
}

enum Woken {
    Look(Option<Ask>),
    Over,
}

impl Source {
    pub(super) async fn run(mut self) {
        let mut wishes = self.feed.wishes();
        let mut wait = FIRST_WAIT;
        loop {
            let first = match self.woken(&mut wishes).await {
                Woken::Look(first) => first,
                Woken::Over => return self.leave_nothing().await,
            };
            let begun = Instant::now();
            let Err(fault) = self.session(first, &mut wishes).await else {
                wait = FIRST_WAIT;
                continue;
            };
            tracing::debug!(%fault, "the screen of an emulator was lost");
            if begun.elapsed() > LONGEST_WAIT {
                wait = FIRST_WAIT;
            }
            if !self.door.is_there() {
                self.feed.say(State::Closed(GONE.to_owned()));
                return;
            }
            self.feed.say(State::Lost {
                why: SILENT.to_owned(),
                retrying: true,
            });
            self.refuse_for(wait, &mut wishes).await;
            wait = (wait * 2).min(LONGEST_WAIT);
        }
    }

    async fn woken(&mut self, wishes: &mut watch::Receiver<Wish>) -> Woken {
        loop {
            let wish = *wishes.borrow_and_update();
            if wish.closed || self.feed.is_over() {
                return Woken::Over;
            }
            if wish.pace != Pace::Paused || !self.left.is_nothing() {
                return Woken::Look(None);
            }
            tokio::select! {
                changed = wishes.changed() => if changed.is_err() {
                    return Woken::Over;
                },
                ask = self.asks.recv() => return match ask {
                    Some(ask) => Woken::Look(Some(ask)),
                    None => Woken::Over,
                },
            }
        }
    }

    async fn refuse_for(&mut self, wait: Duration, wishes: &mut watch::Receiver<Wish>) {
        let refusing = async {
            while let Some(ask) = self.asks.recv().await {
                let _ = ask
                    .answer
                    .send(Err(DeviceError::Refused(SILENT.to_owned())));
            }
            pending::<()>().await;
        };
        tokio::select! {
            () = refusing => {}
            _ = wishes.changed() => {}
            () = sleep(wait) => {}
        }
    }

    async fn session(
        &mut self,
        first: Option<Ask>,
        wishes: &mut watch::Receiver<Wish>,
    ) -> Result<(), Fault> {
        let controller = Controller(Channel::open(&self.door).await?);
        let up_for = Duration::from_millis(controller.health().await?.up_for_ms);
        if matches!(self.feed.state(), State::Starting(_)) {
            let step = if up_for < SLOW_FOR {
                JUST_BOOTED
            } else {
                OPENING
            };
            self.feed.say(State::Starting(step.to_owned()));
        }
        let still_slow = SLOW_FOR.saturating_sub(up_for);
        if !still_slow.is_zero() {
            self.feed.is_slow_for(still_slow);
        }
        let mut hand = Hand::over(&controller, &mut self.left).await?;
        if let Err(fault) = self.work(&controller, &mut hand, first, wishes).await {
            self.left = hand.leaves();
            return Err(fault);
        }
        if wishes.borrow().closed {
            let last_lifts = async {
                while let Some(ask) = self.asks.recv().await {
                    self.serve(&mut hand, ask).await;
                }
            };
            let _ = timeout(LAST_LIFTS, last_lifts).await;
        }
        hand.finish().await;
        Ok(())
    }

    async fn work(
        &mut self,
        controller: &Controller,
        hand: &mut Hand,
        first: Option<Ask>,
        wishes: &mut watch::Receiver<Wish>,
    ) -> Result<(), Fault> {
        if let Some(ask) = first {
            self.serve(hand, ask).await;
        }
        let restarts = wishes.borrow().restarts;
        let mut glass: Option<Glass> = None;
        let mut shown = Pace::Paused;
        loop {
            let wish = *wishes.borrow_and_update();
            if wish.closed || wish.restarts != restarts {
                break;
            }
            if wish.pace != shown {
                glass = match wish.pace {
                    Pace::Paused => None,
                    pace => Some(Glass::open(controller, pace).await?),
                };
                shown = wish.pace;
            }
            tokio::select! {
                changed = wishes.changed() => if changed.is_err() {
                    break;
                },
                picture = next_of(&mut glass) => self.show(picture?, shown),
                ask = self.asks.recv() => match ask {
                    Some(ask) => self.serve(hand, ask).await,
                    None => break,
                },
                heard = hand.heard() => match heard {
                    Heard::ClipboardIsDue => hand.give_back().await,
                    Heard::Ended(fault) => return Err(fault),
                },
                () = sleep(QUIET), if glass.is_none() && !hand.down => break,
            }
        }
        Ok(())
    }

    async fn leave_nothing(mut self) {
        if self.left.is_nothing() || !self.door.is_there() {
            return;
        }
        let settling = async {
            let controller = Controller(Channel::open(&self.door).await?);
            Hand::over(&controller, &mut self.left)
                .await?
                .finish()
                .await;
            Ok::<(), Fault>(())
        };
        match timeout(LAST_LIFTS, settling).await {
            Ok(Ok(())) => {}
            Ok(Err(fault)) => tracing::warn!(%fault, "an emulator may keep a finger down"),
            Err(_) => tracing::warn!("an emulator may keep a finger down, it does not answer"),
        }
    }

    async fn serve(&self, hand: &mut Hand, ask: Ask) {
        let served = hand.serve(ask.want, self.held, self.panel).await;
        let _ = ask.answer.send(served);
    }

    fn show(&mut self, (picture, held): (Picture, Turn), pace: Pace) {
        self.held = held;
        if pace == Pace::Full {
            let side = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
            let (across, down) = (side(picture.size.0), side(picture.size.1));
            self.panel = Some(if held.is_sideways() {
                (down, across)
            } else {
                (across, down)
            });
        }
        self.feed.show(picture);
    }
}

async fn next_of(glass: &mut Option<Glass>) -> Result<(Picture, Turn), Fault> {
    match glass {
        Some(glass) => glass
            .next()
            .await
            .map(|(picture, told)| (picture, told.held)),
        None => pending().await,
    }
}
