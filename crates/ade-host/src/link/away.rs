use std::time::Duration;

use ade_core::StoreTrouble;
use tokio::time::{Instant, sleep_until};

use super::ends::{end_those, held};
use super::holder::{Holder, Order};
use crate::lock::holder;
use crate::wire::ToHost;

const TRIES_BEFORE_IT_IS_GONE: usize = 3;

impl Holder {
    pub(super) async fn waits(&mut self, pause: Duration) -> bool {
        let until = Instant::now() + pause;
        loop {
            tokio::select! {
                () = sleep_until(until) => return true,
                order = self.given.recv() => match order {
                    Some(Order::LetGo) | None => return false,
                    Some(order) => self.puts_by(order),
                },
            }
        }
    }

    pub(super) fn puts_by(&mut self, order: Order) {
        match order {
            Order::Say(order) => {
                if self.fits(&order) {
                    self.unsaid.is_to_be_said(&order);
                    self.was_not_said(order);
                }
            }
            Order::Write(ask, answer) => drop(self.speech.asks(ask, answer)),
            Order::Lend(tools) => drop(self.lent.are(tools)),
            Order::StopAll(answer) => drop(answer),
            Order::Wear(outfit) => drop(self.queue.wears(outfit)),
            Order::Queue(ask, tell) => drop(self.queue.asks(ask, tell)),
            Order::IsEarlier => self.is_earlier = true,
            Order::LetGo => {}
        }
    }

    pub(super) fn was_not_said(&mut self, order: ToHost) {
        if let ToHost::Detach(terminal) = &order {
            held(&self.ends).remove(terminal);
        } else if let Some(order) = self.unsaid.keeps(order) {
            self.is_not_typed(&order);
        }
    }

    fn is_not_typed(&self, order: &ToHost) {
        if let ToHost::Input(terminal, bytes) = order
            && let Some(kept) = held(&self.ends).get(terminal)
        {
            kept.end.was_not_given(bytes.len() as u64);
        }
    }

    pub(super) fn was_tried(&mut self, in_vain: usize, trouble: StoreTrouble, why: &str) {
        if in_vain < TRIES_BEFORE_IT_IS_GONE {
            return;
        }
        if !self.is_back {
            self.speech.is_shut(trouble, why);
        }
        for order in self.unsaid.gives_up_typing() {
            self.is_not_typed(&order);
        }
        end_those(&self.ends, why, |kept| kept.begins.is_some());
        if matches!(holder(&self.place), Ok(None)) {
            end_those(&self.ends, why, |kept| kept.is_told);
        }
    }
}
