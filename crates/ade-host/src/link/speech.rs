use std::collections::BTreeMap;

use ade_bridge::Falls;
use ade_core::{Arrives, BusEvent, BusRecv, Crossing, EventBus, StoreAsk, StoreTrouble, Way, wire};
use tokio::sync::{oneshot, watch};

use crate::letters::Letters;
use crate::serve::BUILD;
use crate::wire::{LedgerIs, NotWritten, ToHost, ToWindow, Welcome};

pub(super) enum Answer {
    Written(oneshot::Sender<Result<(), NotWritten>>),
    Flushed(oneshot::Sender<bool>),
}

impl Answer {
    fn hears(self, error: Option<NotWritten>) {
        match self {
            Answer::Written(tell) => drop(tell.send(error.map_or(Ok(()), Err))),
            Answer::Flushed(tell) => drop(tell.send(error.is_none())),
        }
    }
}

fn not_kept_by(build: &str) -> NotWritten {
    NotWritten {
        trouble: StoreTrouble::HostIsEarlier,
        is_damage: false,
        said: format!("the host of version {build} does not keep it"),
    }
}

struct Side {
    crossing: Crossing,
    arrives: Arrives,
}

pub(super) struct Speech {
    side: Option<Side>,
    letters: Letters,
    last_write: u64,
    writes: BTreeMap<u64, (StoreAsk, Answer)>,
    tells: Tells,
}

#[derive(Clone)]
pub(super) struct Tells {
    pub(super) missed: watch::Sender<u64>,
    pub(super) ledger: watch::Sender<LedgerIs>,
    pub(super) outage: watch::Sender<Option<StoreTrouble>>,
    pub(super) lost: watch::Sender<Vec<BusEvent>>,
    pub(super) falls: watch::Sender<Falls>,
}

impl Default for Tells {
    fn default() -> Self {
        Self {
            missed: watch::Sender::default(),
            ledger: watch::Sender::new(LedgerIs::Opening { copies: false }),
            outage: watch::Sender::default(),
            lost: watch::Sender::default(),
            falls: watch::Sender::default(),
        }
    }
}

impl Speech {
    pub(super) fn over(bus: Option<&EventBus>, tells: Tells) -> Self {
        let side = bus.map(|bus| {
            let crossing = bus.crossing(Way::ToTheHost);
            let arrives = crossing.arrives();
            Side { crossing, arrives }
        });
        Self {
            side,
            letters: Letters::default(),
            last_write: 0,
            writes: BTreeMap::new(),
            tells,
        }
    }

    pub(super) fn here(&self) -> Option<Arrives> {
        self.side.as_ref().map(|side| side.arrives.clone())
    }

    pub(super) async fn leaves(&mut self) -> Option<BusEvent> {
        let Some(side) = &mut self.side else {
            return std::future::pending().await;
        };
        match side.crossing.leaves().await {
            BusRecv::Event(event) => Some(event),
            BusRecv::Lagged(_) => None,
            BusRecv::Closed => std::future::pending().await,
        }
    }

    pub(super) fn waited(&mut self) -> Vec<ToHost> {
        let mut said = Vec::new();
        while let Some(BusRecv::Event(event)) = self.leaves_now() {
            said.extend(self.letter(&event));
        }
        said
    }

    pub(super) fn flushes(&mut self, answer: oneshot::Sender<bool>) -> Vec<ToHost> {
        let mut said = self.waited();
        said.push(self.asks(StoreAsk::Flush, Answer::Flushed(answer)));
        said
    }

    fn leaves_now(&mut self) -> Option<BusRecv> {
        self.side.as_mut()?.crossing.leaves_now()
    }

    pub(super) fn letter(&mut self, event: &BusEvent) -> Option<ToHost> {
        match self.letters.writes(event) {
            Ok(said) => Some(said),
            Err(error) => {
                tracing::error!(%error, "the host does not hear one event");
                None
            }
        }
    }

    pub(super) fn asks(&mut self, ask: StoreAsk, answer: Answer) -> ToHost {
        self.last_write += 1;
        self.writes.insert(self.last_write, (ask.clone(), answer));
        ToHost::Write(self.last_write, ask)
    }

    pub(super) fn asks_a_host_of(
        &mut self,
        build: &str,
        ask: StoreAsk,
        answer: Answer,
    ) -> Option<ToHost> {
        if build != BUILD && ask.is_lost_on_an_earlier_host() {
            answer.hears(Some(not_kept_by(build)));
            return None;
        }
        Some(self.asks(ask, answer))
    }

    pub(super) fn begins_again(&mut self, welcome: &Welcome) -> Vec<ToHost> {
        self.learns(welcome.ledger.clone());
        let lost = self.letters.were_refused(&welcome.refused);
        self.are_lost(lost);
        let mut said = self.letters.again(welcome.heard);
        let writes = self.writes.iter();
        said.extend(writes.map(|(number, (ask, _))| ToHost::Write(*number, ask.clone())));
        said
    }

    pub(super) fn missed(&self, count: u64) {
        self.tells.missed.send_modify(|missed| *missed += count);
    }

    pub(super) fn hears(&mut self, said: ToWindow) {
        match said {
            ToWindow::Event(written) => match (wire::read(&written), &self.side) {
                (Ok(event), Some(side)) => {
                    side.arrives.publish(event);
                }
                (Ok(_), None) => {}
                (Err(error), _) => {
                    tracing::warn!(%error, "an event of the host is passed over");
                    self.missed(1);
                }
            },
            ToWindow::Lagged(count) => self.missed(count),
            ToWindow::Refused(refusal) => {
                let lost = refusal.event.and_then(|it| self.letters.was_refused(it));
                if lost.is_some() {
                    let why = &refusal.why;
                    tracing::error!(%why, "the host did not take a word");
                }
                self.are_lost(lost);
            }
            ToWindow::Heard(number) => self.letters.were_heard(number),
            ToWindow::Written(number, error) => {
                if let Some((_, answer)) = self.writes.remove(&number) {
                    answer.hears(error);
                }
            }
            ToWindow::Ledger(ledger) => self.learns(ledger),
            ToWindow::Falls(falls) => {
                self.tells.falls.send_replace(falls);
            }
            _ => {}
        }
    }

    fn are_lost(&self, words: impl IntoIterator<Item = BusEvent>) {
        let mut words = words.into_iter().peekable();
        if words.peek().is_some() {
            self.tells.lost.send_modify(|lost| lost.extend(words));
        }
    }

    pub(super) fn is_shut(&self, trouble: StoreTrouble, said: &str) {
        self.learns(LedgerIs::Shut(NotWritten {
            trouble,
            is_damage: false,
            said: said.to_owned(),
        }));
    }

    pub(super) fn waits_for_another(&self) {
        self.learns(LedgerIs::Opening { copies: false });
    }

    fn learns(&self, ledger: LedgerIs) {
        self.tells.outage.send_replace(match ledger {
            LedgerIs::Failing(trouble) => Some(trouble),
            _ => None,
        });
        self.tells.ledger.send_replace(ledger);
    }
}

#[cfg(test)]
mod tests {
    use ade_core::week::WeekAsk;

    use super::*;

    fn asked(speech: &mut Speech, build: &str, ask: StoreAsk) -> (Option<ToHost>, Option<bool>) {
        let (answer, mut written) = oneshot::channel();
        let said = speech.asks_a_host_of(build, ask, Answer::Written(answer));
        let answered = written.try_recv().ok().map(|written| written.is_ok());
        (said, answered)
    }

    #[test]
    fn what_an_earlier_host_cannot_keep_is_not_sent_to_it_and_is_answered_at_once() {
        let mut speech = Speech::over(None, Tells::default());
        let of_the_week = StoreAsk::Week {
            ask: WeekAsk::ForgetOpened,
        };
        let (said, answered) = asked(&mut speech, "0.11.0", of_the_week.clone());
        assert_eq!((said, answered), (None, Some(false)));
        assert!(speech.writes.is_empty(), "nothing waits to be sent again");
        let (said, answered) = asked(&mut speech, BUILD, of_the_week.clone());
        assert_eq!(said, Some(ToHost::Write(1, of_the_week)));
        assert_eq!(answered, None, "this host will answer");
        let (said, _) = asked(&mut speech, "0.11.0", StoreAsk::Flush);
        assert_eq!(said, Some(ToHost::Write(2, StoreAsk::Flush)));
    }
}
